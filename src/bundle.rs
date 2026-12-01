use crate::app_data::{backup_app_data, load_app_data_manifest};
use crate::apps::{
    load_app_backup_and_compare, resolve_relative_to_manifest, save_apps_manifest_v2,
    verify_offline_installers,
};
use crate::drivers::{
    collect_inf_files_recursive, export_drivers_with_elevation_if_needed,
    export_network_rescue_report, list_devices,
};
use crate::logger::AppLogger;
use crate::models::{
    AppDataSourceCandidate, AppEntry, BundleInspectResult, FastRestoreBundleManifest,
    IntegrityState, SshFileCandidate, WifiProfileCandidate,
};
use crate::path_env::{load_path_backup, save_path_backup};
use crate::system::get_system_info;
use crate::usb_rescue::probe_directory_writable;
use crate::vault::{create_encrypted_vault_package, VAULT_DEFAULT_FILE_NAME};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullBackupRequest {
    pub output_root: String,
    pub include_drivers: bool,
    pub include_network_rescue: bool,
    pub include_apps: bool,
    #[serde(default)]
    pub include_app_data: bool,
    pub include_path: bool,
    #[serde(default)]
    pub include_secrets_vault: bool,
    pub selected_driver_infs: Vec<String>,
    pub selected_apps: Vec<AppEntry>,
    #[serde(default)]
    pub selected_app_data: Vec<AppDataSourceCandidate>,
    #[serde(default)]
    pub selected_wifi_profiles: Vec<WifiProfileCandidate>,
    #[serde(default)]
    pub selected_ssh_files: Vec<SshFileCandidate>,
    #[serde(default, skip_serializing)]
    pub vault_password: Option<String>,
    #[serde(default)]
    pub source_username: String,
    #[serde(default)]
    pub source_partition: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FullBackupSummary {
    pub bundle_dir: String,
    pub manifest_path: String,
    pub drivers_exported: usize,
    pub network_exported: usize,
    pub apps_saved: usize,
    pub app_installers_saved: usize,
    pub app_data_saved: usize,
    pub app_data_failed: usize,
    pub path_saved: bool,
    pub vault_saved: bool,
    pub vault_wifi_count: usize,
    pub vault_ssh_count: usize,
    pub partial_success: bool,
    pub warnings: Vec<String>,
}

pub fn count_available_app_installers(apps: &[AppEntry], manifest_dir: Option<&Path>) -> usize {
    verify_offline_installers(apps, manifest_dir)
        .into_iter()
        .filter(|c| c.exists && c.integrity_state != IntegrityState::Mismatch)
        .count()
}

pub fn create_full_backup_bundle(
    mut req: FullBackupRequest,
    logger: &AppLogger,
) -> Result<FullBackupSummary, String> {
    let output_root_path = Path::new(&req.output_root);
    let write_probe = probe_directory_writable(output_root_path);
    if !write_probe.writable {
        return Err(write_probe.guidance);
    }

    let stamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let bundle_dir = output_root_path.join(format!("FastRestore_Backup_{stamp}"));
    fs::create_dir_all(&bundle_dir)
        .map_err(|e| format!("Không tạo được thư mục bundle backup: {e}"))?;

    let mut warnings = Vec::new();
    let mut drivers_rel_dir = None;
    let mut network_rescue_rel_dir = None;
    let mut apps_manifest_rel_path = None;
    let mut app_data_manifest_rel_path = None;
    let mut path_backup_rel_path = None;
    let mut hardware_report_rel_path = None;
    let mut secrets_vault_rel_path = None;

    let mut drivers_exported = 0usize;
    let mut network_exported = 0usize;
    let mut apps_saved = 0usize;
    let mut app_installers_saved = 0usize;
    let mut app_data_saved = 0usize;
    let mut app_data_failed = 0usize;
    let mut path_saved = false;
    let mut vault_saved = false;
    let mut vault_wifi_count = 0usize;
    let mut vault_ssh_count = 0usize;
    let mut partial_success = false;

    if req.include_drivers {
        logger.progress("full_backup", 18, "Đang sao lưu driver bên thứ ba...");
        let drv_dir = bundle_dir.join("drivers");
        let mode = if req.selected_driver_infs.is_empty() {
            "all_third_party"
        } else {
            "selected"
        };
        match export_drivers_with_elevation_if_needed(
            &req.selected_driver_infs,
            &drv_dir,
            mode,
            logger,
        ) {
            Ok(res) => {
                drivers_exported = res.exported_count;
                drivers_rel_dir = Some("drivers".to_string());
                if res.failed_count > 0 {
                    partial_success = true;
                    warnings.push(format!("Driver: {} gói không xuất được.", res.failed_count));
                }
            }
            Err(err) => {
                partial_success = true;
                warnings.push(format!("Driver: {err}"));
            }
        }
    }

    if req.include_network_rescue {
        logger.progress(
            "full_backup",
            36,
            "Đang tạo gói cứu mạng ngoại tuyến & báo cáo Hardware ID...",
        );
        let net_dir = bundle_dir.join("network-rescue");
        match export_drivers_with_elevation_if_needed(&[], &net_dir, "network_only", logger) {
            Ok(res) => {
                network_exported = res.exported_count;
                network_rescue_rel_dir = Some("network-rescue".to_string());
                if res.failed_count > 0 {
                    partial_success = true;
                    warnings.push(format!(
                        "Driver mạng: {} gói không xuất được.",
                        res.failed_count
                    ));
                }
            }
            Err(err) => {
                partial_success = true;
                warnings.push(format!("Driver mạng: {err}"));
            }
        }
        if let Ok(devs) = list_devices(logger) {
            if export_network_rescue_report(&net_dir, &devs, logger).is_ok() {
                hardware_report_rel_path =
                    Some("network-rescue/network-rescue-report.txt".to_string());
            }
        }
    }

    if req.include_apps {
        logger.progress("full_backup", 52, "Đang lưu danh sách ứng dụng...");
        let apps_manifest = bundle_dir.join("apps-manifest.json");
        match save_apps_manifest_v2(&req.selected_apps, &apps_manifest, logger) {
            Ok(_) => {
                apps_saved = req.selected_apps.len();
                app_installers_saved =
                    count_available_app_installers(&req.selected_apps, Some(&bundle_dir));
                apps_manifest_rel_path = Some("apps-manifest.json".to_string());
            }
            Err(err) => {
                partial_success = true;
                warnings.push(format!("Danh sách ứng dụng: {err}"));
            }
        }
    }

    if req.include_app_data && !req.selected_app_data.is_empty() {
        logger.progress("full_backup", 68, "Đang sao lưu dữ liệu app đã chọn...");
        let app_data_dir = bundle_dir.join("app-data");
        let sys_info = get_system_info(logger);
        let src_user = if req.source_username.trim().is_empty() {
            sys_info.username
        } else {
            req.source_username.clone()
        };
        let src_part = if req.source_partition.trim().is_empty() {
            std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string())
        } else {
            req.source_partition.clone()
        };
        match backup_app_data(
            &req.selected_app_data,
            &app_data_dir,
            &src_user,
            &src_part,
            logger,
        ) {
            Ok(res) => {
                app_data_saved = res.copied_items;
                app_data_failed = res.failed_count;
                if res.partial_success || res.failed_count > 0 {
                    partial_success = true;
                }
                if !res.manifest_path.is_empty() {
                    app_data_manifest_rel_path =
                        Some("app-data/app-data-manifest.json".to_string());
                }
                for w in res.skipped_messages {
                    warnings.push(format!("Dữ liệu app: {w}"));
                }
            }
            Err(err) => {
                partial_success = true;
                app_data_failed = req.selected_app_data.len();
                warnings.push(format!("Dữ liệu app: {err}"));
            }
        }
    }

    if req.include_path {
        logger.progress(
            "full_backup",
            80,
            "Đang sao lưu User PATH và System PATH...",
        );
        let path_file = bundle_dir.join("path-backup.json");
        match save_path_backup(&path_file, logger) {
            Ok(_) => {
                path_saved = true;
                path_backup_rel_path = Some("path-backup.json".to_string());
            }
            Err(err) => {
                partial_success = true;
                warnings.push(format!("PATH: {err}"));
            }
        }
    }

    let pw_zero = req.vault_password.take().map(Zeroizing::new);
    if req.include_secrets_vault
        && (!req.selected_wifi_profiles.is_empty() || !req.selected_ssh_files.is_empty())
    {
        logger.progress("full_backup", 90, "Đang tạo gói mã hóa Wi-Fi / SSH...");
        if let Some(pw) = pw_zero.as_deref() {
            let vault_out = bundle_dir.join(VAULT_DEFAULT_FILE_NAME);
            match create_encrypted_vault_package(
                &req.selected_wifi_profiles,
                &req.selected_ssh_files,
                &vault_out,
                pw,
                None,
                None,
                logger,
            ) {
                Ok(vr) => {
                    vault_saved = true;
                    vault_wifi_count = vr.wifi_count;
                    vault_ssh_count = vr.ssh_count;
                    secrets_vault_rel_path = Some(VAULT_DEFAULT_FILE_NAME.to_string());
                    for w in vr.warnings {
                        partial_success = true;
                        warnings.push(format!("Gói mã hóa: {w}"));
                    }
                }
                Err(err) => {
                    partial_success = true;
                    warnings.push(format!("Gói mã hóa Wi-Fi/SSH: {err}"));
                }
            }
        } else {
            partial_success = true;
            warnings
                .push("Gói mã hóa Wi-Fi/SSH được bật nhưng thiếu mật khẩu; đã bỏ qua.".to_string());
        }
    }

    let manifest = FastRestoreBundleManifest {
        schema_version: 2,
        created_at: Local::now().to_rfc3339(),
        system_info: get_system_info(logger),
        drivers_rel_dir,
        network_rescue_rel_dir,
        apps_manifest_rel_path,
        app_installers_count: app_installers_saved,
        app_data_manifest_rel_path,
        path_backup_rel_path,
        hardware_report_rel_path,
        secrets_vault_rel_path,
    };

    let manifest_path = bundle_dir.join("fastrestore-bundle.json");
    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Lỗi tuần tự hóa bundle manifest: {e}"))?;
    fs::write(&manifest_path, json)
        .map_err(|e| format!("Không ghi được file bundle manifest: {e}"))?;

    logger.progress(
        "full_backup",
        100,
        if partial_success {
            "Sao lưu hoàn tất một phần (có mục cần chú ý)."
        } else {
            "Đã hoàn tất tạo gói sao lưu hệ thống."
        },
    );

    Ok(FullBackupSummary {
        bundle_dir: bundle_dir.to_string_lossy().to_string(),
        manifest_path: manifest_path.to_string_lossy().to_string(),
        drivers_exported,
        network_exported,
        apps_saved,
        app_installers_saved,
        app_data_saved,
        app_data_failed,
        path_saved,
        vault_saved,
        vault_wifi_count,
        vault_ssh_count,
        partial_success,
        warnings,
    })
}

pub fn inspect_backup_bundle(
    bundle_dir: &Path,
    logger: &AppLogger,
) -> Result<BundleInspectResult, String> {
    if !bundle_dir.exists() || !bundle_dir.is_dir() {
        return Err(format!(
            "Thư mục backup không tồn tại: {}",
            bundle_dir.display()
        ));
    }

    let bundle_manifest_path = bundle_dir.join("fastrestore-bundle.json");
    if bundle_manifest_path.is_file() {
        let raw = fs::read_to_string(&bundle_manifest_path)
            .map_err(|e| format!("Không đọc được fastrestore-bundle.json: {e}"))?;
        let manifest: FastRestoreBundleManifest = serde_json::from_str(&raw)
            .map_err(|e| format!("fastrestore-bundle.json sai định dạng: {e}"))?;

        let drivers_dir = manifest
            .drivers_rel_dir
            .as_deref()
            .and_then(|rel| resolve_relative_to_manifest(bundle_dir, rel).ok())
            .filter(|p| p.is_dir());
        let driver_inf_count = drivers_dir
            .as_deref()
            .and_then(|d| collect_inf_files_recursive(d).ok())
            .map(|v| v.len())
            .unwrap_or(0);

        let network_dir = manifest
            .network_rescue_rel_dir
            .as_deref()
            .and_then(|rel| resolve_relative_to_manifest(bundle_dir, rel).ok())
            .filter(|p| p.is_dir());
        let network_inf_count = network_dir
            .as_deref()
            .and_then(|d| collect_inf_files_recursive(d).ok())
            .map(|v| v.len())
            .unwrap_or(0);

        let apps_path = manifest
            .apps_manifest_rel_path
            .as_deref()
            .and_then(|rel| resolve_relative_to_manifest(bundle_dir, rel).ok())
            .filter(|p| p.is_file());
        let (apps_count, app_installers_count) = apps_path
            .as_deref()
            .and_then(|p| {
                load_app_backup_and_compare(p, logger).ok().map(|r| {
                    let inst = count_available_app_installers(&r.apps, p.parent());
                    (r.apps.len(), inst)
                })
            })
            .unwrap_or((0, manifest.app_installers_count));

        let current_profile = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default"));

        let app_data_path = manifest
            .app_data_manifest_rel_path
            .as_deref()
            .and_then(|rel| resolve_relative_to_manifest(bundle_dir, rel).ok())
            .filter(|p| p.is_file());
        let app_data_count = app_data_path
            .as_deref()
            .and_then(|p| load_app_data_manifest(p, &current_profile).ok())
            .map(|(m, _)| m.items.len())
            .unwrap_or(0);

        let path_file = manifest
            .path_backup_rel_path
            .as_deref()
            .and_then(|rel| resolve_relative_to_manifest(bundle_dir, rel).ok())
            .filter(|p| p.is_file());
        let path_entries_count = path_file
            .as_deref()
            .and_then(|p| load_path_backup(p).ok())
            .map(|s| s.user_path.entries.len() + s.system_path.entries.len())
            .unwrap_or(0);

        let report_path = manifest
            .hardware_report_rel_path
            .as_deref()
            .and_then(|rel| resolve_relative_to_manifest(bundle_dir, rel).ok())
            .filter(|p| p.is_file());

        let secrets_vault_path = manifest
            .secrets_vault_rel_path
            .as_deref()
            .and_then(|rel| resolve_relative_to_manifest(bundle_dir, rel).ok())
            .filter(|p| p.is_file())
            .or_else(|| {
                let p = bundle_dir.join(VAULT_DEFAULT_FILE_NAME);
                p.is_file().then_some(p)
            });

        return Ok(BundleInspectResult {
            bundle_dir: bundle_dir.to_string_lossy().to_string(),
            format_detected: "fastrestore_v2_bundle".to_string(),
            manifest: Some(manifest),
            drivers_dir: drivers_dir.map(|p| p.to_string_lossy().to_string()),
            driver_inf_count,
            network_rescue_dir: network_dir.map(|p| p.to_string_lossy().to_string()),
            network_inf_count,
            apps_manifest_path: apps_path.map(|p| p.to_string_lossy().to_string()),
            apps_count,
            app_installers_count,
            app_data_manifest_path: app_data_path.map(|p| p.to_string_lossy().to_string()),
            app_data_count,
            path_backup_path: path_file.map(|p| p.to_string_lossy().to_string()),
            path_entries_count,
            hardware_report_path: report_path.map(|p| p.to_string_lossy().to_string()),
            secrets_vault_path: secrets_vault_path.map(|p| p.to_string_lossy().to_string()),
        });
    }

    let inf_count = collect_inf_files_recursive(bundle_dir)
        .map(|v| v.len())
        .unwrap_or(0);
    let mut apps_manifest_path = None;
    let mut apps_count = 0usize;
    let mut app_installers_count = 0usize;
    let mut app_data_manifest_path = None;
    let mut app_data_count = 0usize;
    let mut path_backup_path = None;
    let mut path_entries_count = 0usize;
    let secrets_vault_path = {
        let p = bundle_dir.join(VAULT_DEFAULT_FILE_NAME);
        if p.is_file() {
            Some(p.to_string_lossy().to_string())
        } else {
            None
        }
    };
    let current_profile = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default"));

    for cand in [
        bundle_dir.join("app-data").join("app-data-manifest.json"),
        bundle_dir.join("app-data-manifest.json"),
    ] {
        if cand.is_file() {
            if let Ok((m, _)) = load_app_data_manifest(&cand, &current_profile) {
                app_data_count = m.items.len();
                app_data_manifest_path = Some(cand.to_string_lossy().to_string());
                break;
            }
        }
    }

    if let Ok(entries) = fs::read_dir(bundle_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file()
                && p.extension()
                    .and_then(|s| s.to_str())
                    .map(|e| e.eq_ignore_ascii_case("json"))
                    .unwrap_or(false)
            {
                if app_data_manifest_path.is_none() {
                    if let Ok((m, _)) = load_app_data_manifest(&p, &current_profile) {
                        app_data_count = m.items.len();
                        app_data_manifest_path = Some(p.to_string_lossy().to_string());
                        continue;
                    }
                }
                if path_backup_path.is_none() {
                    if let Ok(snap) = load_path_backup(&p) {
                        path_entries_count =
                            snap.user_path.entries.len() + snap.system_path.entries.len();
                        path_backup_path = Some(p.to_string_lossy().to_string());
                        continue;
                    }
                }
                if apps_manifest_path.is_none() {
                    if let Ok(loaded) = load_app_backup_and_compare(&p, logger) {
                        apps_count = loaded.apps.len();
                        app_installers_count =
                            count_available_app_installers(&loaded.apps, p.parent());
                        apps_manifest_path = Some(p.to_string_lossy().to_string());
                    }
                }
            }
        }
    }

    Ok(BundleInspectResult {
        bundle_dir: bundle_dir.to_string_lossy().to_string(),
        format_detected: if inf_count > 0
            || apps_manifest_path.is_some()
            || app_data_manifest_path.is_some()
            || path_backup_path.is_some()
            || secrets_vault_path.is_some()
        {
            "legacy_or_standalone_folder".to_string()
        } else {
            "empty_or_unrecognized".to_string()
        },
        manifest: None,
        drivers_dir: if inf_count > 0 {
            Some(bundle_dir.to_string_lossy().to_string())
        } else {
            None
        },
        driver_inf_count: inf_count,
        network_rescue_dir: None,
        network_inf_count: 0,
        apps_manifest_path,
        apps_count,
        app_installers_count,
        app_data_manifest_path,
        app_data_count,
        path_backup_path,
        path_entries_count,
        hardware_report_path: None,
        secrets_vault_path,
    })
}
