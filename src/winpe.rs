use crate::apps::save_apps_manifest_v2;
use crate::elevation::{is_elevated, run_elevated_job};
use crate::logger::AppLogger;
use crate::models::{
    AppEntry, CompareStatus, DismBackupResult, DismDriverItem, DismInjectResult, DrvloadResult,
    ElevatedJob, OfflineHiveBackupResult, PathBackupSnapshot, PathScope, PathScopeSnapshot,
    StorageDriveInfo, UserProfileInfo, WindowsPartitionInfo,
};
use crate::path_env::split_path_entries;
use crate::system::{command_hidden, normalize_windows_product_name};
use chrono::Local;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(windows)]
use winreg::enums::{RegType, HKEY_LOCAL_MACHINE, KEY_READ};
#[cfg(windows)]
use winreg::RegKey;

struct OfflineHiveMount {
    mount_key: String,
    loaded: bool,
}

impl OfflineHiveMount {
    fn load(hive_path: &Path, subkey_suffix: &str) -> Result<Self, String> {
        let mount_key = format!(r"HKLM\FR_OFFLINE_{}_{}", std::process::id(), subkey_suffix);
        let out = command_hidden("reg")
            .args(["load", &mount_key, &hive_path.to_string_lossy()])
            .output()
            .map_err(|e| format!("Không chạy được reg load: {e}"))?;

        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            return Err(format!(
                "reg load thất bại ({}): {} {}",
                hive_path.display(),
                err,
                stdout
            ));
        }
        Ok(Self {
            mount_key,
            loaded: true,
        })
    }

    fn subkey_path(&self) -> &str {
        self.mount_key
            .strip_prefix(r"HKLM\")
            .unwrap_or(&self.mount_key)
    }
}

impl Drop for OfflineHiveMount {
    fn drop(&mut self) {
        if self.loaded {
            let _ = command_hidden("reg")
                .args(["unload", &self.mount_key])
                .output();
            self.loaded = false;
        }
    }
}

pub fn format_control_set_name(current_num: u32) -> String {
    let clamped = if current_num == 0 { 1 } else { current_num };
    format!("ControlSet{clamped:03}")
}

fn file_present_or_protected(path: &Path) -> bool {
    match fs::metadata(path) {
        Ok(m) => m.is_file(),
        Err(e) => e.kind() == std::io::ErrorKind::PermissionDenied,
    }
}

pub fn is_valid_windows_root(root: &Path) -> bool {
    let win = root.join("Windows");
    file_present_or_protected(&win.join("System32").join("config").join("SOFTWARE"))
        && file_present_or_protected(&win.join("System32").join("config").join("SYSTEM"))
        && win.join("System32").join("ntoskrnl.exe").is_file()
}

pub fn discover_target_user_profiles(root: &Path) -> Vec<UserProfileInfo> {
    let mut profiles = Vec::new();
    let users_dir = root.join("Users");
    let Ok(entries) = fs::read_dir(&users_dir) else {
        return profiles;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let username = entry.file_name().to_string_lossy().to_string();
        if matches!(
            username.to_ascii_lowercase().as_str(),
            "public" | "default" | "default user" | "all users" | "desktop.ini"
        ) {
            continue;
        }
        let ntuser = path.join("NTUSER.DAT");
        let valid_live_profile =
            file_present_or_protected(&ntuser) && path.join("AppData").is_dir();
        if ntuser.is_file() || valid_live_profile {
            profiles.push(UserProfileInfo {
                username,
                profile_dir: path.to_string_lossy().to_string(),
                ntuser_dat_path: ntuser.to_string_lossy().to_string(),
            });
        }
    }
    profiles.sort_by(|a, b| {
        a.username
            .to_ascii_lowercase()
            .cmp(&b.username.to_ascii_lowercase())
    });
    profiles
}

#[cfg(windows)]
fn read_active_control_set(hklm: &RegKey, sys_subkey: &str) -> String {
    let select_path = format!(r"{sys_subkey}\Select");
    if let Ok(sel_key) = hklm.open_subkey_with_flags(&select_path, KEY_READ) {
        if let Ok(cur) = sel_key.get_value::<u32, _>("Current") {
            return format_control_set_name(cur);
        }
        if let Ok(def) = sel_key.get_value::<u32, _>("Default") {
            return format_control_set_name(def);
        }
    }
    "ControlSet001".to_string()
}

pub fn discover_windows_partitions(include_x_drive: bool) -> Vec<WindowsPartitionInfo> {
    let mut found = Vec::new();
    for letter in b'C'..=b'Z' {
        let ch = letter as char;
        if !include_x_drive && ch == 'X' {
            continue;
        }
        let drive_root = format!("{ch}:\\");
        let root_path = PathBuf::from(&drive_root);
        if !is_valid_windows_root(&root_path) {
            continue;
        }

        let (volume_label, _volume_serial, free_gb, total_gb) = query_volume_stats(&drive_root);
        let (
            mut os_name,
            mut display_version,
            mut build_number,
            mut architecture,
            mut computer_name,
            active_control_set,
        ) = read_offline_partition_metadata(&root_path);
        let sys_drive = std::env::var("SystemDrive")
            .map(|d| format!("{}\\", d.trim_end_matches('\\')))
            .unwrap_or_default();
        if build_number.is_empty() && drive_root.eq_ignore_ascii_case(&sys_drive) {
            let live = crate::system::get_system_info(&AppLogger::new(
                std::env::temp_dir().join("fastrestore_scan.tmp"),
            ));
            os_name = live.os_name;
            display_version = live.display_version;
            build_number = live.build_number;
            architecture = live.architecture;
            computer_name = std::env::var("COMPUTERNAME").unwrap_or_default();
        }
        let user_profiles = discover_target_user_profiles(&root_path);

        found.push(WindowsPartitionInfo {
            drive_root,
            windows_dir: root_path.join("Windows").to_string_lossy().to_string(),
            volume_label,
            os_name,
            display_version,
            build_number,
            architecture,
            computer_name,
            active_control_set,
            user_profiles,
            free_gb,
            total_gb,
        });
    }
    found
}

pub fn list_storage_drives() -> Vec<StorageDriveInfo> {
    let mut drives = Vec::new();
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
        const DRIVE_REMOVABLE: u32 = 2;
        const DRIVE_FIXED: u32 = 3;

        let sys_drive = std::env::var("SystemDrive")
            .map(|d| format!("{}\\", d.trim_end_matches('\\')))
            .unwrap_or_else(|_| "C:\\".to_string());

        for letter in b'C'..=b'Z' {
            let ch = letter as char;
            let root = format!("{ch}:\\");
            let w: Vec<u16> = std::ffi::OsStr::new(&root)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let kind = unsafe { GetDriveTypeW(w.as_ptr()) };
            if kind != DRIVE_REMOVABLE && kind != DRIVE_FIXED {
                continue;
            }
            let (label, volume_serial, free_gb, total_gb) = query_volume_stats(&root);
            if total_gb <= 0.01 {
                continue;
            }
            drives.push(StorageDriveInfo {
                is_removable: kind == DRIVE_REMOVABLE,
                is_system_drive: root.eq_ignore_ascii_case(&sys_drive),
                drive_root: root,
                label,
                volume_serial,
                free_gb,
                total_gb,
            });
        }
        drives.sort_by(|a, b| {
            b.is_removable
                .cmp(&a.is_removable)
                .then_with(|| a.is_system_drive.cmp(&b.is_system_drive))
                .then_with(|| a.drive_root.cmp(&b.drive_root))
        });
    }
    drives
}

#[cfg(windows)]
fn query_volume_stats(drive_root: &str) -> (String, String, f64, f64) {
    use std::os::windows::ffi::OsStrExt;
    let root_w: Vec<u16> = std::ffi::OsStr::new(drive_root)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut vol_buf = [0u16; 260];
    let mut vol_serial: u32 = 0;
    let ok_vol = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetVolumeInformationW(
            root_w.as_ptr(),
            vol_buf.as_mut_ptr(),
            vol_buf.len() as u32,
            &mut vol_serial,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
        )
    };
    let (label, volume_serial) = if ok_vol != 0 {
        let end = vol_buf.iter().position(|&c| c == 0).unwrap_or(0);
        let lbl = String::from_utf16_lossy(&vol_buf[..end]);
        let ser = if vol_serial != 0 {
            format!("{vol_serial:08X}")
        } else {
            String::new()
        };
        (lbl, ser)
    } else {
        (String::new(), String::new())
    };

    let mut free_avail: u64 = 0;
    let mut total_bytes: u64 = 0;
    let ok_space = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            root_w.as_ptr(),
            &mut free_avail,
            &mut total_bytes,
            std::ptr::null_mut(),
        )
    };
    let (free_gb, total_gb) = if ok_space != 0 {
        const GB: f64 = 1024.0 * 1024.0 * 1024.0;
        (free_avail as f64 / GB, total_bytes as f64 / GB)
    } else {
        (0.0, 0.0)
    };
    (label, volume_serial, free_gb, total_gb)
}

#[cfg(not(windows))]
fn query_volume_stats(_drive_root: &str) -> (String, String, f64, f64) {
    (String::new(), String::new(), 0.0, 0.0)
}

fn read_offline_partition_metadata(
    root: &Path,
) -> (String, String, String, String, String, String) {
    let mut os_name = "Windows".to_string();
    let mut display_version = String::new();
    let mut build_number = String::new();
    let mut arch = if root.join("Windows").join("SysWOW64").is_dir() {
        "x64".to_string()
    } else {
        "Unknown".to_string()
    };
    let mut computer_name = String::new();
    let mut active_cs = "ControlSet001".to_string();

    #[cfg(windows)]
    {
        let sw_hive = root
            .join("Windows")
            .join("System32")
            .join("config")
            .join("SOFTWARE");
        if let Ok(mount) = OfflineHiveMount::load(&sw_hive, "SW_META") {
            let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
            let cv_path = format!(
                r"{}\Microsoft\Windows NT\CurrentVersion",
                mount.subkey_path()
            );
            if let Ok(key) = hklm.open_subkey_with_flags(&cv_path, KEY_READ) {
                let raw_os: String = key.get_value("ProductName").unwrap_or_default();
                display_version = key.get_value("DisplayVersion").unwrap_or_default();
                build_number = key.get_value("CurrentBuild").unwrap_or_default();
                if !raw_os.is_empty() {
                    os_name = normalize_windows_product_name(&raw_os, &build_number);
                }
            }
        }

        let sys_hive = root
            .join("Windows")
            .join("System32")
            .join("config")
            .join("SYSTEM");
        if let Ok(mount) = OfflineHiveMount::load(&sys_hive, "SYS_META") {
            let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
            active_cs = read_active_control_set(&hklm, mount.subkey_path());
            let cn_path = format!(
                r"{}\{active_cs}\Control\ComputerName\ComputerName",
                mount.subkey_path()
            );
            if let Ok(key) = hklm.open_subkey_with_flags(&cn_path, KEY_READ) {
                computer_name = key.get_value("ComputerName").unwrap_or_default();
            }
            let env_path = format!(
                r"{}\{active_cs}\Control\Session Manager\Environment",
                mount.subkey_path()
            );
            if let Ok(key) = hklm.open_subkey_with_flags(&env_path, KEY_READ) {
                let pa: String = key.get_value("PROCESSOR_ARCHITECTURE").unwrap_or_default();
                if pa.eq_ignore_ascii_case("AMD64") {
                    arch = "x64".to_string();
                } else if !pa.is_empty() {
                    arch = pa;
                }
            }
        }
    }

    (
        os_name,
        display_version,
        build_number,
        arch,
        computer_name,
        active_cs,
    )
}

pub fn run_drvload(inf_paths: &[PathBuf], logger: &AppLogger) -> Result<DrvloadResult, String> {
    if inf_paths.is_empty() {
        return Err("Chưa chọn file .inf nào để nạp vào WinPE bằng Drvload.".to_string());
    }

    let mut loaded_count = 0usize;
    let mut failed_count = 0usize;
    let mut messages = Vec::new();
    let mut str_paths = Vec::new();

    for path in inf_paths {
        let p_str = path.to_string_lossy().to_string();
        str_paths.push(p_str.clone());
        let out = command_hidden("drvload")
            .arg(&p_str)
            .output()
            .map_err(|e| format!("Không chạy được drvload.exe: {e}"))?;

        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let msg = format!("{} -> {} {}", p_str, stdout, stderr)
            .trim()
            .to_string();
        if out.status.success() {
            loaded_count += 1;
            logger.info(format!("Drvload OK: {msg}"));
        } else {
            failed_count += 1;
            logger.warn(format!("Drvload lỗi: {msg}"));
        }
        messages.push(msg);
    }

    Ok(DrvloadResult {
        inf_paths: str_paths,
        loaded_count,
        failed_count,
        messages,
    })
}

pub fn parse_dism_drivers_table(output: &str) -> Vec<DismDriverItem> {
    let mut items = Vec::new();
    let mut started = false;
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("----") {
            started = true;
            continue;
        }
        if !started {
            continue;
        }
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        if cols.len() >= 7 {
            items.push(DismDriverItem {
                published_name: cols[0].to_string(),
                original_file_name: cols[1].to_string(),
                inbox: cols[2].eq_ignore_ascii_case("yes"),
                class_name: cols[3].to_string(),
                provider_name: cols[4].to_string(),
                date: cols[5].to_string(),
                version: cols[6].to_string(),
            });
        }
    }
    items
}

pub fn dism_export_with_elevation_if_needed(
    target_root: &Path,
    output_dir: &Path,
    logger: &AppLogger,
) -> Result<DismBackupResult, String> {
    if is_elevated() {
        return dism_export_direct(target_root, output_dir, logger);
    }
    logger.info("DISM Export-Driver yêu cầu quyền Quản trị, đang xin phép UAC...");
    let job = ElevatedJob::DismBackup {
        target_root: target_root.to_string_lossy().to_string(),
        output_dir: output_dir.to_string_lossy().to_string(),
    };
    let json = run_elevated_job(&job)?;
    serde_json::from_str(&json).map_err(|e| e.to_string())
}

pub fn dism_export_direct(
    target_root: &Path,
    output_dir: &Path,
    logger: &AppLogger,
) -> Result<DismBackupResult, String> {
    if !is_valid_windows_root(target_root) {
        return Err(format!(
            "Phân vùng đích không chứa hệ điều hành Windows hợp lệ: {}",
            target_root.display()
        ));
    }
    fs::create_dir_all(output_dir)
        .map_err(|e| format!("Không tạo được thư mục sao lưu driver DISM: {e}"))?;

    let image_arg = format!("/Image:{}", target_root.display());
    let dest_arg = format!("/Destination:{}", output_dir.display());

    logger.progress(
        "dism_backup",
        20,
        "Đang xuất driver từ Windows đang tắt qua DISM...",
    );
    let list_out = command_hidden("dism")
        .args(["/English", &image_arg, "/Get-Drivers", "/Format:Table"])
        .output();
    let drivers = list_out
        .ok()
        .filter(|o| o.status.success())
        .map(|o| parse_dism_drivers_table(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default();

    let out = command_hidden("dism")
        .args(["/English", &image_arg, "/Export-Driver", &dest_arg])
        .output()
        .map_err(|e| format!("Không chạy được dism.exe: {e}"))?;

    let log_text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout).trim(),
        String::from_utf8_lossy(&out.stderr).trim()
    )
    .trim()
    .to_string();

    if !out.status.success() {
        return Err(format!("DISM /Export-Driver thất bại: {log_text}"));
    }

    let manifest_path = output_dir.join("drivers-manifest.json");
    let manifest_json = serde_json::json!({
        "schemaVersion": 2,
        "createdAt": Local::now().to_rfc3339(),
        "mode": "dism_offline_export",
        "targetImage": target_root.to_string_lossy(),
        "drivers": drivers,
    });
    fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&manifest_json).unwrap_or_default(),
    )
    .map_err(|e| format!("Không ghi được manifest DISM: {e}"))?;

    logger.progress("dism_backup", 100, "Đã xuất xong driver qua DISM.");
    Ok(DismBackupResult {
        target_image: target_root.to_string_lossy().to_string(),
        output_dir: output_dir.to_string_lossy().to_string(),
        manifest_path: manifest_path.to_string_lossy().to_string(),
        driver_count: drivers.len(),
        output_log: log_text,
    })
}

pub fn dism_inject_with_elevation_if_needed(
    target_root: &Path,
    source_dir: &Path,
    logger: &AppLogger,
) -> Result<DismInjectResult, String> {
    if is_elevated() {
        return dism_inject_direct(target_root, source_dir, logger);
    }
    logger.info("DISM Add-Driver yêu cầu quyền Quản trị, đang xin phép UAC...");
    let job = ElevatedJob::DismInject {
        target_root: target_root.to_string_lossy().to_string(),
        source_dir: source_dir.to_string_lossy().to_string(),
    };
    let json = run_elevated_job(&job)?;
    serde_json::from_str(&json).map_err(|e| e.to_string())
}

pub fn parse_dism_add_driver_counts(output: &str) -> (usize, usize) {
    let mut added = 0usize;
    let mut failed = 0usize;
    for line in output.lines() {
        let lower = line.to_ascii_lowercase();
        if lower.contains(".inf") && (lower.contains("installing ") || lower.contains("found ")) {
            if lower.contains("failed") || lower.contains("error") {
                failed += 1;
            } else if lower.contains("the driver package was installed")
                || lower.contains("installed")
            {
                added += 1;
            }
        }
    }
    (added, failed)
}

pub fn dism_inject_direct(
    target_root: &Path,
    source_dir: &Path,
    logger: &AppLogger,
) -> Result<DismInjectResult, String> {
    if !is_valid_windows_root(target_root) {
        return Err(format!(
            "Phân vùng đích không hợp lệ: {}",
            target_root.display()
        ));
    }
    if !source_dir.is_dir() {
        return Err(format!(
            "Thư mục chứa INF không tồn tại: {}",
            source_dir.display()
        ));
    }

    let image_arg = format!("/Image:{}", target_root.display());
    let drv_arg = format!("/Driver:{}", source_dir.display());
    logger.progress(
        "dism_inject",
        30,
        "Đang thêm driver INF vào Windows đích bằng DISM...",
    );

    let out = command_hidden("dism")
        .args(["/English", &image_arg, "/Add-Driver", &drv_arg, "/Recurse"])
        .output()
        .map_err(|e| format!("Không chạy được dism.exe: {e}"))?;

    let log_text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout).trim(),
        String::from_utf8_lossy(&out.stderr).trim()
    )
    .trim()
    .to_string();

    let (added_count, failed_count) = parse_dism_add_driver_counts(&log_text);
    if !out.status.success() && added_count == 0 {
        return Err(format!("DISM /Add-Driver thất bại: {log_text}"));
    }

    logger.progress(
        "dism_inject",
        100,
        "DISM đã hoàn tất nạp driver vào bản Windows đích.",
    );
    Ok(DismInjectResult {
        target_image: target_root.to_string_lossy().to_string(),
        source_dir: source_dir.to_string_lossy().to_string(),
        added_count,
        failed_count,
        output_log: log_text,
    })
}

pub fn backup_offline_hives_with_elevation_if_needed(
    target_root: &Path,
    selected_username: &str,
    output_dir: &Path,
    logger: &AppLogger,
) -> Result<OfflineHiveBackupResult, String> {
    if is_elevated() {
        return backup_offline_hives_direct(target_root, selected_username, output_dir, logger);
    }
    logger.info("Đọc registry hive Windows đang tắt cần quyền Quản trị, đang xin phép UAC...");
    let job = ElevatedJob::OfflineHiveBackup {
        target_root: target_root.to_string_lossy().to_string(),
        selected_username: selected_username.to_string(),
        output_dir: output_dir.to_string_lossy().to_string(),
    };
    let json = run_elevated_job(&job)?;
    serde_json::from_str(&json).map_err(|e| e.to_string())
}

pub fn backup_offline_hives_direct(
    target_root: &Path,
    selected_username: &str,
    output_dir: &Path,
    logger: &AppLogger,
) -> Result<OfflineHiveBackupResult, String> {
    if !is_valid_windows_root(target_root) {
        return Err(format!(
            "Phân vùng Windows đích không hợp lệ: {}",
            target_root.display()
        ));
    }
    let profiles = discover_target_user_profiles(target_root);
    let chosen_profile = if selected_username.trim().is_empty() {
        profiles.first().cloned()
    } else {
        profiles
            .iter()
            .find(|p| p.username.eq_ignore_ascii_case(selected_username.trim()))
            .cloned()
    };

    let chosen_user = chosen_profile.ok_or_else(|| {
        format!(
            "Không tìm thấy hồ sơ người dùng '{}' (có NTUSER.DAT) trên phân vùng {}.",
            selected_username,
            target_root.display()
        )
    })?;

    fs::create_dir_all(output_dir)
        .map_err(|e| format!("Không tạo được thư mục xuất backup offline: {e}"))?;

    let mut warnings = Vec::new();
    let mut apps: Vec<AppEntry> = Vec::new();
    let mut seen_apps = HashSet::new();

    let mut active_control_set = "ControlSet001".to_string();
    let mut sys_raw_path = String::new();
    let mut sys_reg_type = "REG_EXPAND_SZ".to_string();
    let mut user_raw_path = String::new();
    let mut user_reg_type = "REG_SZ".to_string();

    #[cfg(windows)]
    {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let sys_hive = target_root
            .join("Windows")
            .join("System32")
            .join("config")
            .join("SYSTEM");
        match OfflineHiveMount::load(&sys_hive, "SYS_BK") {
            Ok(mount) => {
                active_control_set = read_active_control_set(&hklm, mount.subkey_path());
                let env_sub = format!(
                    r"{}\{active_control_set}\Control\Session Manager\Environment",
                    mount.subkey_path()
                );
                if let Ok(key) = hklm.open_subkey_with_flags(&env_sub, KEY_READ) {
                    if let Ok(raw) = key.get_raw_value("Path") {
                        sys_raw_path = decode_reg_utf16(&raw.bytes);
                        sys_reg_type = match raw.vtype {
                            RegType::REG_EXPAND_SZ => "REG_EXPAND_SZ".to_string(),
                            RegType::REG_SZ => "REG_SZ".to_string(),
                            other => format!("{other:?}"),
                        };
                    }
                }
            }
            Err(e) => warnings.push(format!("Không đọc được SYSTEM hive: {e}")),
        }

        let sw_hive = target_root
            .join("Windows")
            .join("System32")
            .join("config")
            .join("SOFTWARE");
        match OfflineHiveMount::load(&sw_hive, "SW_BK") {
            Ok(mount) => {
                collect_uninstall_apps(
                    &hklm,
                    &format!(
                        r"{}\Microsoft\Windows\CurrentVersion\Uninstall",
                        mount.subkey_path()
                    ),
                    &mut apps,
                    &mut seen_apps,
                );
                collect_uninstall_apps(
                    &hklm,
                    &format!(
                        r"{}\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
                        mount.subkey_path()
                    ),
                    &mut apps,
                    &mut seen_apps,
                );
            }
            Err(e) => warnings.push(format!("Không đọc được SOFTWARE hive: {e}")),
        }

        let ntuser = PathBuf::from(&chosen_user.ntuser_dat_path);
        match OfflineHiveMount::load(&ntuser, "USR_BK") {
            Ok(mount) => {
                let env_sub = format!(r"{}\Environment", mount.subkey_path());
                if let Ok(key) = hklm.open_subkey_with_flags(&env_sub, KEY_READ) {
                    if let Ok(raw) = key.get_raw_value("Path") {
                        user_raw_path = decode_reg_utf16(&raw.bytes);
                        user_reg_type = match raw.vtype {
                            RegType::REG_EXPAND_SZ => "REG_EXPAND_SZ".to_string(),
                            RegType::REG_SZ => "REG_SZ".to_string(),
                            other => format!("{other:?}"),
                        };
                    }
                }
                collect_uninstall_apps(
                    &hklm,
                    &format!(
                        r"{}\Software\Microsoft\Windows\CurrentVersion\Uninstall",
                        mount.subkey_path()
                    ),
                    &mut apps,
                    &mut seen_apps,
                );
            }
            Err(e) => warnings.push(format!(
                "Không đọc được NTUSER.DAT của {}: {e}",
                chosen_user.username
            )),
        }
    }

    let apps_manifest_path = if !apps.is_empty() {
        let p = output_dir.join("apps-manifest.json");
        Some(save_apps_manifest_v2(&apps, &p, logger)?)
    } else {
        None
    };

    let user_entries = split_path_entries(&user_raw_path);
    let sys_entries = split_path_entries(&sys_raw_path);
    let total_path = user_entries.len() + sys_entries.len();

    let path_backup_path =
        if total_path > 0 || !sys_raw_path.is_empty() || !user_raw_path.is_empty() {
            let p = output_dir.join("path-backup.json");
            let snap = PathBackupSnapshot {
                schema_version: 2,
                created_at: Local::now().to_rfc3339(),
                source_username: chosen_user.username.clone(),
                source_user_profile: format!(r"C:\Users\{}", chosen_user.username),
                user_path: PathScopeSnapshot {
                    scope: PathScope::User,
                    raw_value: user_raw_path,
                    reg_type: user_reg_type,
                    entries: user_entries,
                },
                system_path: PathScopeSnapshot {
                    scope: PathScope::System,
                    raw_value: sys_raw_path,
                    reg_type: sys_reg_type,
                    entries: sys_entries,
                },
            };
            let json = serde_json::to_string_pretty(&snap).unwrap_or_default();
            fs::write(&p, json).map_err(|e| format!("Không ghi được path-backup.json: {e}"))?;
            Some(p.to_string_lossy().to_string())
        } else {
            None
        };

    Ok(OfflineHiveBackupResult {
        target_image: target_root.to_string_lossy().to_string(),
        selected_username: chosen_user.username,
        active_control_set,
        output_dir: output_dir.to_string_lossy().to_string(),
        apps_manifest_path,
        apps_count: apps.len(),
        path_backup_path,
        path_entries_count: total_path,
        warnings,
    })
}

#[cfg(windows)]
fn decode_reg_utf16(bytes: &[u8]) -> String {
    let mut words: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    while words.last() == Some(&0) {
        words.pop();
    }
    String::from_utf16_lossy(&words)
}

#[cfg(windows)]
fn collect_uninstall_apps(
    hklm: &RegKey,
    subkey: &str,
    out: &mut Vec<AppEntry>,
    seen: &mut HashSet<String>,
) {
    let Ok(parent) = hklm.open_subkey_with_flags(subkey, KEY_READ) else {
        return;
    };
    for key_name in parent.enum_keys().flatten() {
        let Ok(app_key) = parent.open_subkey_with_flags(&key_name, KEY_READ) else {
            continue;
        };
        let display_name: String = app_key.get_value("DisplayName").unwrap_or_default();
        let trimmed = display_name.trim().to_string();
        if trimmed.is_empty() {
            continue;
        }
        let sys_comp: u32 = app_key.get_value("SystemComponent").unwrap_or(0);
        if sys_comp == 1 {
            continue;
        }
        let version: String = app_key.get_value("DisplayVersion").unwrap_or_default();
        let publisher: String = app_key.get_value("Publisher").unwrap_or_default();
        let dedup_key = format!(
            "{}|{}",
            trimmed.to_ascii_lowercase(),
            version.trim().to_ascii_lowercase()
        );
        if !seen.insert(dedup_key) {
            continue;
        }
        out.push(AppEntry {
            name: trimmed,
            id: key_name,
            version: version.trim().to_string(),
            installed_version: String::new(),
            available_version: String::new(),
            source: if publisher.trim().is_empty() {
                "registry".to_string()
            } else {
                publisher.trim().to_string()
            },
            manifest_status: "Installed".to_string(),
            compare_status: CompareStatus::Unverified,
            catalog_supported: false,
            ineligible_reason: Some(
                "Trích xuất từ Registry Windows offline — đối chiếu hoặc cài lại sau khi boot vào Windows đích."
                    .to_string(),
            ),
            installer_type: None,
            supports_custom_install_dir: false,
            installer_rel_path: None,
            installer_abs_path: None,
            installer_sha256: None,
            installer_url: None,
            download_status: None,
            download_reason: None,
            cli_commands: Vec::new(),
            extract_dir: None,
        });
    }
}
