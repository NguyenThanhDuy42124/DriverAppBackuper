use super::classify::{build_driver_export_plan, parse_driver_backup_scope, scope_to_wire_str};
use super::setupapi::{list_devices, list_driver_snapshot};
use crate::elevation::{is_elevated, run_elevated_job};
use crate::logger::AppLogger;
use crate::models::{
    DriverBackupManifest, DriverBackupResult, DriverDeviceItem, DriverExportItem,
    DriverExportStatus, DriverPackageGroup, DriverRestoreItemResult, DriverRestoreResult,
    ElevatedJob, NetworkReportResult, VendorLookupHint,
};
use crate::system::{command_hidden, get_system_info};
use chrono::Local;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

pub fn export_drivers_with_elevation_if_needed(
    inf_names: &[String],
    output_dir: &Path,
    mode: &str,
    logger: &AppLogger,
) -> Result<DriverBackupResult, String> {
    if is_elevated() {
        return export_drivers_direct(inf_names, output_dir, mode, false, logger);
    }

    match export_drivers_direct(inf_names, output_dir, mode, false, logger) {
        Ok(res) => Ok(res),
        Err(err) if is_access_denied_text(&err) => {
            logger.warn("pnputil /export-driver yêu cầu quyền Quản trị, đang xin phép UAC...");
            let job = ElevatedJob::ExportDrivers {
                inf_names: inf_names.to_vec(),
                output_dir: output_dir.to_string_lossy().to_string(),
                mode: mode.to_string(),
            };
            let json = run_elevated_job(&job)?;
            serde_json::from_str(&json).map_err(|e| e.to_string())
        }
        Err(err) => Err(err),
    }
}

pub fn export_drivers_direct(
    inf_names: &[String],
    output_dir: &Path,
    mode: &str,
    used_elevation: bool,
    logger: &AppLogger,
) -> Result<DriverBackupResult, String> {
    fs::create_dir_all(output_dir)
        .map_err(|e| format!("Không tạo được thư mục sao lưu driver: {e}"))?;

    let scope = parse_driver_backup_scope(mode);
    let snapshot = list_driver_snapshot(logger)?;
    let plan = build_driver_export_plan(&snapshot, scope, inf_names, output_dir);

    if plan.packages.is_empty() && plan.pre_skipped.is_empty() {
        return Err(
            "Không tìm thấy gói driver bên thứ ba (oem*.inf) phù hợp trong phạm vi đã chọn."
                .to_string(),
        );
    }

    if plan.unclassified_excluded_count > 0 {
        logger.info(format!(
            "Phạm vi ngoài mạng tự động giữ riêng {} gói chưa xác định nhóm (không tự xếp vào ngoài mạng).",
            plan.unclassified_excluded_count
        ));
    }

    let mut items = plan.pre_skipped;
    let mut exported_count = 0usize;
    let mut skipped_count = items.len();
    let mut failed_count = 0usize;
    let total = plan.packages.len();

    for (idx, pkg) in plan.packages.iter().enumerate() {
        let out = command_hidden("pnputil")
            .args([
                "/export-driver",
                pkg.published_inf.as_str(),
                &output_dir.to_string_lossy(),
            ])
            .output()
            .map_err(|e| format!("Lỗi chạy pnputil /export-driver: {e}"))?;

        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let combined = if stderr.is_empty() {
            stdout.clone()
        } else {
            format!("{stdout} {stderr}").trim().to_string()
        };

        if !out.status.success() && is_access_denied_text(&combined) && !used_elevation {
            return Err("Access is denied (0x80070005)".to_string());
        }

        let lower_msg = combined.to_ascii_lowercase();
        let status = if out.status.success() {
            exported_count += 1;
            DriverExportStatus::Exported
        } else if code == 259 || lower_msg.contains("no more data") {
            skipped_count += 1;
            DriverExportStatus::Skipped
        } else {
            failed_count += 1;
            DriverExportStatus::Failed
        };
        let success = status == DriverExportStatus::Exported;

        let tag = match status {
            DriverExportStatus::Exported => "Thành công",
            DriverExportStatus::Skipped => "Bỏ qua",
            DriverExportStatus::Failed => "Lỗi",
        };
        let percent = (((idx + 1) * 100) / total.max(1)) as u8;
        logger.progress(
            "driver_backup",
            percent,
            format!(
                "[{tag}] {} ({}): {combined}",
                pkg.published_inf, pkg.original_inf
            ),
        );

        items.push(DriverExportItem {
            inf_name: pkg.published_inf.clone(),
            original_inf_name: pkg.original_inf.clone(),
            device_names: pkg.attached_device_names.clone(),
            is_network: pkg.group == DriverPackageGroup::Network,
            success,
            status,
            group: Some(pkg.group),
            attached_to_device: Some(pkg.attached_to_device),
            message: combined,
        });
    }

    let sys = get_system_info(logger);
    let manifest = DriverBackupManifest {
        schema_version: 2,
        created_at: Local::now().to_rfc3339(),
        mode: scope_to_wire_str(scope).to_string(),
        system_manufacturer: sys.manufacturer,
        system_model: sys.model,
        os_summary: format!(
            "{} {} (Build {})",
            sys.os_name, sys.display_version, sys.build_number
        ),
        architecture: sys.architecture,
        exported_infs: items.clone(),
        devices_snapshot: snapshot.devices,
    };

    let manifest_path = output_dir.join("drivers-manifest.json");
    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Không tuần tự hóa được manifest driver: {e}"))?;
    fs::write(&manifest_path, json).map_err(|e| format!("Không ghi được manifest driver: {e}"))?;

    Ok(DriverBackupResult {
        output_dir: output_dir.to_string_lossy().to_string(),
        manifest_path: manifest_path.to_string_lossy().to_string(),
        exported_count,
        skipped_count,
        failed_count,
        scope: Some(scope_to_wire_str(scope).to_string()),
        items,
        used_elevation,
    })
}

pub fn collect_inf_files_recursive(folder: &Path) -> Result<Vec<PathBuf>, String> {
    if !folder.exists() || !folder.is_dir() {
        return Err(format!(
            "Thư mục driver không tồn tại: {}",
            folder.display()
        ));
    }
    let mut infs = Vec::new();
    collect_infs_inner(folder, &mut infs)?;
    infs.sort();
    Ok(infs)
}

fn collect_infs_inner(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries =
        fs::read_dir(dir).map_err(|e| format!("Không đọc được thư mục {}: {e}", dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if crate::apps::is_symlink_or_reparse_point(&path) {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            collect_infs_inner(&path, out)?;
        } else if meta.is_file()
            && path
                .extension()
                .and_then(|s| s.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("inf"))
                .unwrap_or(false)
        {
            out.push(path);
        }
    }
    Ok(())
}

pub fn restore_drivers_with_elevation(
    folder_path: &Path,
    logger: &AppLogger,
) -> Result<DriverRestoreResult, String> {
    let infs = collect_inf_files_recursive(folder_path)?;
    if infs.is_empty() {
        return Err(format!(
            "Không tìm thấy tệp .inf nào trong thư mục: {}",
            folder_path.display()
        ));
    }

    if is_elevated() {
        return restore_drivers_direct(folder_path, false, logger);
    }

    logger.info("Khôi phục driver cần quyền Quản trị, đang mở hộp thoại UAC...");
    let job = ElevatedJob::RestoreDrivers {
        folder_path: folder_path.to_string_lossy().to_string(),
    };
    let json = run_elevated_job(&job)?;
    serde_json::from_str(&json).map_err(|e| e.to_string())
}

pub fn restore_drivers_direct(
    folder_path: &Path,
    used_elevation: bool,
    logger: &AppLogger,
) -> Result<DriverRestoreResult, String> {
    let inf_files = collect_inf_files_recursive(folder_path)?;
    if inf_files.is_empty() {
        return Err("Không tìm thấy tệp .inf nào để khôi phục.".to_string());
    }

    let before_devices = list_devices(logger).unwrap_or_default();
    let before_problems: HashMap<String, DriverDeviceItem> = before_devices
        .iter()
        .filter(|d| d.is_problem)
        .map(|d| (d.instance_id.clone(), d.clone()))
        .collect();

    let mut items = Vec::new();
    let mut store_added_count = 0;
    let mut store_already_present_count = 0;
    let mut store_failed_count = 0;
    let mut reboot_required = false;
    let total = inf_files.len();

    for (idx, inf_path) in inf_files.iter().enumerate() {
        let inf_str = inf_path.to_string_lossy().to_string();
        let file_name = inf_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| inf_str.clone());

        let out = command_hidden("pnputil")
            .args(["/add-driver", &inf_str, "/install"])
            .output()
            .map_err(|e| format!("Không chạy được pnputil /add-driver: {e}"))?;

        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let message = if stderr.is_empty() {
            stdout
        } else {
            format!("{stdout} {stderr}").trim().to_string()
        };
        let msg_lower = message.to_ascii_lowercase();

        let item_reboot = code == 3010 || msg_lower.contains("reboot");
        if item_reboot {
            reboot_required = true;
        }

        let already_exists = code == 259
            || msg_lower.contains("already exists")
            || msg_lower.contains("up-to-date")
            || msg_lower.contains("no more data is available");

        let added_to_store = out.status.success() || item_reboot || already_exists;
        let installed = out.status.success() || item_reboot;

        if !added_to_store {
            store_failed_count += 1;
        } else if already_exists && !out.status.success() {
            store_already_present_count += 1;
        } else {
            store_added_count += 1;
        }

        let percent = (((idx + 1) * 90) / total.max(1)) as u8;
        logger.progress(
            "driver_restore",
            percent,
            format!("{file_name} (code {code}): {message}"),
        );

        items.push(DriverRestoreItemResult {
            inf_path: inf_str,
            file_name,
            added_to_store,
            already_exists,
            installed,
            reboot_required: item_reboot,
            exit_code: code,
            message,
        });
    }

    let scan_out = command_hidden("pnputil").args(["/scan-devices"]).output();
    let (rescan_performed, rescan_message) = match scan_out {
        Ok(o) => (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).trim().to_string(),
        ),
        Err(e) => (false, format!("Lỗi quét lại thiết bị: {e}")),
    };

    let after_devices = list_devices(logger).unwrap_or_default();
    let after_problems: Vec<DriverDeviceItem> = after_devices
        .iter()
        .filter(|d| d.is_problem)
        .cloned()
        .collect();
    let after_problem_ids: HashSet<String> = after_problems
        .iter()
        .map(|d| d.instance_id.clone())
        .collect();

    let resolved_devices: Vec<String> = before_problems
        .iter()
        .filter(|(id, _)| !after_problem_ids.contains(*id))
        .map(|(_, dev)| format!("{} ({})", dev.device_name, dev.instance_id))
        .collect();

    logger.progress(
        "driver_restore",
        100,
        format!(
            "Hoàn tất khôi phục driver: thêm {store_added_count}, sẵn có {store_already_present_count}, lỗi {store_failed_count}"
        ),
    );

    Ok(DriverRestoreResult {
        source_folder: folder_path.to_string_lossy().to_string(),
        total_inf: total,
        store_added_count,
        store_already_present_count,
        store_failed_count,
        reboot_required,
        rescan_performed,
        rescan_message,
        devices_before_problem: before_problems.len(),
        devices_after_problem: after_problems.len(),
        resolved_devices,
        remaining_problem_devices: after_problems,
        items,
        used_elevation,
    })
}

pub fn build_lookup_hints(manufacturer: &str, hardware_id: &str) -> Vec<VendorLookupHint> {
    let encoded_hwid = url_encode_query(hardware_id);
    let mut hints = vec![VendorLookupHint {
        label: "Microsoft Update Catalog (tra theo Hardware ID)".to_string(),
        url: format!("https://www.catalog.update.microsoft.com/Search.aspx?q={encoded_hwid}"),
    }];

    let mfg = manufacturer.to_ascii_lowercase();
    if mfg.contains("dell") {
        hints.push(VendorLookupHint {
            label: "Dell Support Drivers".to_string(),
            url: "https://www.dell.com/support/home/".to_string(),
        });
    } else if mfg.contains("lenovo") {
        hints.push(VendorLookupHint {
            label: "Lenovo PC Support".to_string(),
            url: "https://pcsupport.lenovo.com/".to_string(),
        });
    } else if mfg.contains("hp") || mfg.contains("hewlett") {
        hints.push(VendorLookupHint {
            label: "HP Software & Drivers".to_string(),
            url: "https://support.hp.com/drivers".to_string(),
        });
    } else if mfg.contains("asus") {
        hints.push(VendorLookupHint {
            label: "ASUS Download Center".to_string(),
            url: "https://www.asus.com/support/download-center/".to_string(),
        });
    } else if mfg.contains("acer") {
        hints.push(VendorLookupHint {
            label: "Acer Drivers & Manuals".to_string(),
            url: "https://www.acer.com/support/drivers-and-manuals".to_string(),
        });
    } else if mfg.contains("msi") {
        hints.push(VendorLookupHint {
            label: "MSI Support".to_string(),
            url: "https://www.msi.com/support/".to_string(),
        });
    }

    let hw_upper = hardware_id.to_ascii_uppercase();
    if hw_upper.contains("VEN_8086") {
        hints.push(VendorLookupHint {
            label: "Intel Driver Support".to_string(),
            url: "https://www.intel.com/content/www/us/en/support/detect.html".to_string(),
        });
    } else if hw_upper.contains("VEN_10EC") {
        hints.push(VendorLookupHint {
            label: "Realtek Downloads".to_string(),
            url: "https://www.realtek.com/Download/Index?cate_id=194".to_string(),
        });
    }

    hints
}

fn url_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub fn export_network_rescue_report(
    output_dir: &Path,
    devices: &[DriverDeviceItem],
    logger: &AppLogger,
) -> Result<NetworkReportResult, String> {
    fs::create_dir_all(output_dir)
        .map_err(|e| format!("Không tạo được thư mục xuất báo cáo USB: {e}"))?;

    let sys = get_system_info(logger);
    let relevant: Vec<DriverDeviceItem> = devices
        .iter()
        .filter(|d| d.is_network || d.is_problem)
        .cloned()
        .collect();

    let report_devices = if relevant.is_empty() {
        devices.to_vec()
    } else {
        relevant
    };
    let problem_count = report_devices.iter().filter(|d| d.is_problem).count();

    let mut txt = String::new();
    txt.push_str("=== FASTRESTORE - BÁO CÁO CỨU DRIVER & MẠNG NGOẠI TUYẾN ===\n");
    txt.push_str(&format!("Thời gian xuất : {}\n", Local::now().to_rfc3339()));
    txt.push_str(&format!(
        "Hãng / Model   : {} | {}\n",
        sys.manufacturer, sys.model
    ));
    txt.push_str(&format!(
        "Windows        : {} {} (Build {}.{})\n",
        sys.os_name, sys.display_version, sys.build_number, sys.ubr
    ));
    txt.push_str(&format!("Kiến trúc      : {}\n", sys.architecture));
    txt.push_str("\nLƯU Ý QUAN TRỌNG:\n");
    txt.push_str(
        "- Tải gói driver mới cần thực hiện trên một máy tính khác có kết nối Internet.\n",
    );
    txt.push_str(
        "- Khả năng cài đặt phụ thuộc đúng Hardware ID, phiên bản Windows và kiến trúc máy.\n",
    );
    txt.push_str("- Chỉ tải từ Microsoft Update Catalog hoặc trang hỗ trợ chính thức của hãng.\n");
    txt.push_str("- Không ép cài driver không khớp hoặc tắt kiểm tra chữ ký số.\n");
    txt.push_str("- Lưu ý WinPE: Khả năng dùng Wi-Fi trong WinPE phụ thuộc bản WinPE và thành phần WLAN tích hợp sẵn, không phải cứ nạp INF là chạy được Wi-Fi trong PE.\n");
    txt.push_str("\nHƯỚNG DẪN XỬ LÝ GÓI TẢI VỀ:\n");
    txt.push_str("1. Gói .CAB (Microsoft Update Catalog): giải nén vào 1 thư mục trên USB (ví dụ: expand file.cab -F:* thu_muc_driver), sau đó nạp vào Windows bằng PnPUtil / DISM.\n");
    txt.push_str("2. Gói .ZIP: giải nén toàn bộ giữ nguyên các file .inf/.cat/.sys vào thư mục trên USB rồi nạp bằng FastRestore.\n");
    txt.push_str("3. Trình cài OEM (.EXE): chạy trình cài trực tiếp trên Windows đích hoặc dùng tùy chọn Extract của hãng để trích xuất thư mục chứa .inf.\n\n");

    for (idx, dev) in report_devices.iter().enumerate() {
        txt.push_str(&format!(
            "--- Thiết bị #{}: {} ---\n",
            idx + 1,
            dev.device_name
        ));
        txt.push_str(&format!("  Class       : {}\n", dev.class_name));
        txt.push_str(&format!("  Status      : {}\n", dev.status));
        if let Some(code) = &dev.problem_code {
            txt.push_str(&format!("  ProblemCode : {}\n", code));
        }
        txt.push_str(&format!(
            "  INF hiện tại: {}\n",
            if dev.inf_name.is_empty() {
                "(Chưa có driver)"
            } else {
                &dev.inf_name
            }
        ));
        txt.push_str(&format!("  Instance ID : {}\n", dev.instance_id));
        txt.push_str("  Hardware IDs:\n");
        for hw in &dev.hardware_ids {
            txt.push_str(&format!("    - {}\n", hw));
        }
        if !dev.compatible_ids.is_empty() {
            txt.push_str("  Compatible IDs:\n");
            for cid in dev.compatible_ids.iter().take(4) {
                txt.push_str(&format!("    - {}\n", cid));
            }
        }
        if let Some(primary_hw) = dev.hardware_ids.first() {
            for hint in build_lookup_hints(&sys.manufacturer, primary_hw) {
                txt.push_str(&format!("  Tra cứu ({}): {}\n", hint.label, hint.url));
            }
        }
        txt.push('\n');
    }

    let txt_path = output_dir.join("network-rescue-report.txt");
    let json_path = output_dir.join("network-rescue-report.json");
    fs::write(&txt_path, txt).map_err(|e| format!("Không ghi được file báo cáo TXT: {e}"))?;

    let json_payload = serde_json::json!({
        "schemaVersion": 2,
        "createdAt": Local::now().to_rfc3339(),
        "system": sys,
        "devices": report_devices,
    });
    fs::write(
        &json_path,
        serde_json::to_string_pretty(&json_payload).unwrap_or_default(),
    )
    .map_err(|e| format!("Không ghi được file báo cáo JSON: {e}"))?;

    logger.info(format!(
        "Đã xuất báo cáo Hardware ID ra {}",
        txt_path.display()
    ));

    Ok(NetworkReportResult {
        txt_path: txt_path.to_string_lossy().to_string(),
        json_path: json_path.to_string_lossy().to_string(),
        device_count: report_devices.len(),
        problem_count,
        devices: report_devices,
    })
}

fn is_access_denied_text(msg: &str) -> bool {
    let lower = msg.to_ascii_lowercase();
    lower.contains("access is denied")
        || lower.contains("0x80070005")
        || lower.contains("administrator")
        || lower.contains("elevated")
}
