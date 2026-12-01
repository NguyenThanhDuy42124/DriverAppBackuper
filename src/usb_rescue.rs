use crate::apps::is_symlink_or_reparse_point;
use crate::logger::AppLogger;
use crate::models::{RecentUsbSelection, RescueUsbCandidate, StorageDriveInfo, WriteProbeResult};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const RECENT_USB_FILE_NAME: &str = "recent-usb.json";
pub const SDIO_REL_EXE_PATH: &str = r"Portable\SDIO\SDIO_x64_R891.exe";
pub const STORAGE_F6_REL_DIR: &str = r"Drivers\Storage_F6";

#[derive(Debug, Clone, Default)]
pub struct ProbedUsbLayout {
    pub has_backups_dir: bool,
    pub has_storage_f6_dir: bool,
    pub storage_f6_dir: Option<String>,
    pub sdio_exe_path: Option<String>,
    pub is_exe_drive: bool,
}

pub fn recent_usb_config_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|p| p.join("FastRestore").join(RECENT_USB_FILE_NAME))
}

pub fn load_recent_usb_from_path(path: &Path) -> Option<RecentUsbSelection> {
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<RecentUsbSelection>(&raw).ok()
}

pub fn save_recent_usb_to_path(selection: &RecentUsbSelection, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if fs::symlink_metadata(parent).is_ok() && is_symlink_or_reparse_point(parent) {
            return Err("Từ chối ghi cấu hình USB qua symlink/junction.".to_string());
        }
        fs::create_dir_all(parent)
            .map_err(|e| format!("Không tạo được thư mục cấu hình FastRestore: {e}"))?;
    }
    let json = serde_json::to_string_pretty(selection)
        .map_err(|e| format!("Lỗi tuần tự hóa recent-usb.json: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Không ghi được recent-usb.json: {e}"))?;
    Ok(())
}

pub fn load_recent_usb_selection() -> Option<RecentUsbSelection> {
    recent_usb_config_path().and_then(|p| load_recent_usb_from_path(&p))
}

pub fn save_recent_usb_selection(selection: &RecentUsbSelection) -> Result<(), String> {
    let Some(path) = recent_usb_config_path() else {
        return Err("Không xác định được %LOCALAPPDATA% để lưu recent-usb.json.".to_string());
    };
    save_recent_usb_to_path(selection, &path)
}

pub fn drive_root_prefix(path: &Path) -> String {
    let s = path.to_string_lossy();
    let bytes = s.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        let letter = (bytes[0] as char).to_ascii_uppercase();
        return format!("{letter}:\\");
    }
    String::new()
}

pub fn probe_usb_layout(drive_root: &str, exe_path: Option<&Path>) -> ProbedUsbLayout {
    let root = Path::new(drive_root);
    let backups_dir = root.join("Backups");
    let has_backups_dir = backups_dir.is_dir() && !is_symlink_or_reparse_point(&backups_dir);

    let storage_f6 = root.join("Drivers").join("Storage_F6");
    let has_storage_f6_dir = storage_f6.is_dir() && !is_symlink_or_reparse_point(&storage_f6);
    let storage_f6_dir = if has_storage_f6_dir {
        Some(storage_f6.to_string_lossy().to_string())
    } else {
        None
    };

    let sdio = root.join("Portable").join("SDIO").join("SDIO_x64_R891.exe");
    let sdio_exe_path = if sdio.is_file() && !is_symlink_or_reparse_point(&sdio) {
        Some(sdio.to_string_lossy().to_string())
    } else {
        None
    };

    let is_exe_drive = exe_path
        .map(|ep| {
            let er = drive_root_prefix(ep);
            !er.is_empty() && er.eq_ignore_ascii_case(drive_root)
        })
        .unwrap_or(false);

    ProbedUsbLayout {
        has_backups_dir,
        has_storage_f6_dir,
        storage_f6_dir,
        sdio_exe_path,
        is_exe_drive,
    }
}

pub fn rank_rescue_usb_candidates_with_probe<F>(
    drives: &[StorageDriveInfo],
    recent: Option<&RecentUsbSelection>,
    probe_fn: F,
) -> Vec<RescueUsbCandidate>
where
    F: Fn(&StorageDriveInfo) -> ProbedUsbLayout,
{
    let mut out = Vec::new();
    for d in drives {
        let layout = probe_fn(d);
        if d.is_system_drive && !d.is_removable && !layout.is_exe_drive {
            continue;
        }
        let matched_recent_serial = recent
            .map(|r| {
                !r.volume_serial.trim().is_empty()
                    && !d.volume_serial.trim().is_empty()
                    && d.volume_serial
                        .trim()
                        .eq_ignore_ascii_case(r.volume_serial.trim())
            })
            .unwrap_or(false);
        let matched_recent_label = recent
            .map(|r| {
                !r.volume_label.trim().is_empty()
                    && !d.label.trim().is_empty()
                    && d.label.trim().eq_ignore_ascii_case(r.volume_label.trim())
            })
            .unwrap_or(false);

        let mut score = 0i32;
        if matched_recent_serial && matched_recent_label {
            score += 1000;
        } else if matched_recent_serial {
            score += 750;
        } else if matched_recent_label {
            score += 300;
        }
        if d.is_removable {
            score += 120;
        }
        if !d.is_system_drive {
            score += 80;
        }
        if layout.has_storage_f6_dir {
            score += 90;
        }
        if layout.sdio_exe_path.is_some() {
            score += 70;
        }
        if layout.has_backups_dir {
            score += 60;
        }
        if layout.is_exe_drive {
            score += 50;
        }

        let suggested_backup_dir = if let Some(rec) = recent.filter(|_| matched_recent_serial) {
            let rel = rec.relative_backup_subdir.trim().trim_matches(['\\', '/']);
            if !rel.is_empty() && !rel.contains("..") && !rel.contains(':') {
                Path::new(&d.drive_root)
                    .join(rel)
                    .to_string_lossy()
                    .to_string()
            } else if layout.has_backups_dir {
                Path::new(&d.drive_root)
                    .join("Backups")
                    .to_string_lossy()
                    .to_string()
            } else {
                Path::new(&d.drive_root)
                    .join("FastRestore_Backups")
                    .to_string_lossy()
                    .to_string()
            }
        } else if layout.has_backups_dir {
            Path::new(&d.drive_root)
                .join("Backups")
                .to_string_lossy()
                .to_string()
        } else {
            Path::new(&d.drive_root)
                .join("FastRestore_Backups")
                .to_string_lossy()
                .to_string()
        };

        out.push(RescueUsbCandidate {
            drive_root: d.drive_root.clone(),
            label: d.label.clone(),
            volume_serial: d.volume_serial.clone(),
            is_removable: d.is_removable,
            free_gb: d.free_gb,
            total_gb: d.total_gb,
            has_backups_dir: layout.has_backups_dir,
            has_storage_f6_dir: layout.has_storage_f6_dir,
            storage_f6_dir: layout.storage_f6_dir,
            sdio_exe_path: layout.sdio_exe_path,
            is_exe_drive: layout.is_exe_drive,
            matched_recent_serial,
            matched_recent_label,
            suggested_backup_dir,
            score,
        });
    }

    out.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.drive_root.cmp(&b.drive_root))
    });
    out
}

pub fn discover_rescue_usb_candidates(
    drives: &[StorageDriveInfo],
    recent: Option<&RecentUsbSelection>,
    exe_path: Option<&Path>,
) -> Vec<RescueUsbCandidate> {
    rank_rescue_usb_candidates_with_probe(drives, recent, |d| {
        probe_usb_layout(&d.drive_root, exe_path)
    })
}

pub fn build_recent_selection_for_dest(
    dest_dir: &Path,
    drives: &[StorageDriveInfo],
) -> Option<RecentUsbSelection> {
    let dest_root = drive_root_prefix(dest_dir);
    if dest_root.is_empty() {
        return None;
    }
    let drive = drives
        .iter()
        .find(|d| d.drive_root.eq_ignore_ascii_case(&dest_root))?;
    if drive.volume_serial.trim().is_empty() {
        return None;
    }
    let rel = dest_dir
        .strip_prefix(&drive.drive_root)
        .ok()
        .map(|p| p.to_string_lossy().replace('/', "\\"))
        .unwrap_or_else(|| "Backups".to_string());
    Some(RecentUsbSelection {
        volume_serial: drive.volume_serial.clone(),
        volume_label: drive.label.clone(),
        relative_backup_subdir: if rel.is_empty() {
            "Backups".to_string()
        } else {
            rel
        },
    })
}

pub fn find_best_storage_f6_dir(candidates: &[RescueUsbCandidate]) -> Option<PathBuf> {
    for c in candidates {
        if let Some(ref p) = c.storage_f6_dir {
            let pb = PathBuf::from(p);
            if pb.is_dir() && !is_symlink_or_reparse_point(&pb) {
                return Some(pb);
            }
        }
    }
    None
}

pub fn find_best_sdio_exe(candidates: &[RescueUsbCandidate]) -> Option<PathBuf> {
    for c in candidates {
        if let Some(ref p) = c.sdio_exe_path {
            let pb = PathBuf::from(p);
            if pb.is_file() && !is_symlink_or_reparse_point(&pb) {
                return Some(pb);
            }
        }
    }
    None
}

fn detect_nearby_driveprotect_hint(target_dir: &Path) -> (bool, String) {
    let root_s = drive_root_prefix(target_dir);
    if root_s.is_empty() {
        return (false, String::new());
    }
    let root = Path::new(&root_s);
    let dp_present = root
        .join("Portable")
        .join("Ntfs_drive_protection")
        .join("DriveProtect_x64.exe")
        .exists()
        || root
            .join("Portable")
            .join("Ntfs_drive_protection")
            .join("DriveProtect.exe")
            .exists();
    let unprotected = root.join("_Unprotected");
    let unprot_note = if unprotected.is_dir() {
        format!(
            " Hoặc chọn thư mục không khóa như '{}'.",
            unprotected.display()
        )
    } else {
        String::new()
    };
    (dp_present, unprot_note)
}

fn format_write_blocked_result(target_dir: &Path, err: &std::io::Error) -> WriteProbeResult {
    let raw_code = err.raw_os_error();
    let blocked_by_perm = err.kind() == std::io::ErrorKind::PermissionDenied
        || raw_code == Some(5)
        || raw_code == Some(19)
        || raw_code == Some(6009);
    let (dp_present, unprot_note) = detect_nearby_driveprotect_hint(target_dir);
    let likely_drive_protect = blocked_by_perm;
    let guidance = format!(
        "Không thể ghi vào '{}'.{dp_note} Hãy tự mở DriveProtect (hoặc gỡ bảo vệ ghi USB) để mở khóa, hoặc thêm thư mục này vào Unprotected List trong DriveProtect rồi thử lại.{unprot_note} FastRestore không tự sửa ACL hay thay đổi cấu hình DriveProtect.",
        target_dir.display(),
        dp_note = if dp_present {
            " Phát hiện DriveProtect trên ổ này."
        } else {
            ""
        }
    );
    WriteProbeResult {
        target_dir: target_dir.to_string_lossy().to_string(),
        writable: false,
        likely_drive_protect,
        reason: format!("Thử ghi bị từ chối: {err}"),
        guidance,
    }
}

/// Tests real writeability directly in `target_dir` using an ephemeral probe file,
/// cleaning up any newly created directories/probe files and never altering ACLs.
pub fn probe_directory_writable(target_dir: &Path) -> WriteProbeResult {
    if is_symlink_or_reparse_point(target_dir) {
        return WriteProbeResult {
            target_dir: target_dir.to_string_lossy().to_string(),
            writable: false,
            likely_drive_protect: false,
            reason: "Đường dẫn đích là symlink hoặc junction.".to_string(),
            guidance: "Hãy chọn một thư mục thật trên USB hoặc ổ dữ liệu.".to_string(),
        };
    }

    let mut created_dirs: Vec<PathBuf> = Vec::new();
    if !target_dir.exists() {
        let mut to_create = Vec::new();
        let mut cur = target_dir.to_path_buf();
        while !cur.exists() {
            to_create.push(cur.clone());
            let Some(p) = cur.parent() else {
                break;
            };
            cur = p.to_path_buf();
        }
        to_create.reverse();
        for dir in to_create {
            if let Err(e) = fs::create_dir(&dir) {
                for cd in created_dirs.iter().rev() {
                    let _ = fs::remove_dir(cd);
                }
                return format_write_blocked_result(target_dir, &e);
            }
            created_dirs.push(dir);
        }
    }

    let cleanup_created = |dirs: &[PathBuf]| {
        for cd in dirs.iter().rev() {
            let _ = fs::remove_dir(cd);
        }
    };

    let mut rnd = [0u8; 4];
    let _ = getrandom::getrandom(&mut rnd);
    let probe_path = target_dir.join(format!(
        ".fastrestore-write-probe-{}-{}.tmp",
        std::process::id(),
        hex::encode(rnd)
    ));

    let write_res = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe_path)
        .and_then(|mut f| {
            f.write_all(b"FR_WRITE_PROBE\n")?;
            f.flush()
        });

    let _ = fs::remove_file(&probe_path);
    cleanup_created(&created_dirs);

    match write_res {
        Ok(()) => WriteProbeResult {
            target_dir: target_dir.to_string_lossy().to_string(),
            writable: true,
            likely_drive_protect: false,
            reason: "Ghi thử thành công.".to_string(),
            guidance: String::new(),
        },
        Err(e) => format_write_blocked_result(target_dir, &e),
    }
}

pub fn launch_sdio_offline(sdio_exe: &Path, logger: &AppLogger) -> Result<(), String> {
    if is_symlink_or_reparse_point(sdio_exe) || !sdio_exe.is_file() {
        return Err(format!(
            "Không tìm thấy tệp SDIO hợp lệ tại: {}",
            sdio_exe.display()
        ));
    }
    let fname = sdio_exe.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if !fname.eq_ignore_ascii_case("SDIO_x64_R891.exe") {
        return Err(format!(
            "Chỉ cho phép mở SDIO_x64_R891.exe trên USB; từ chối tệp '{}'.",
            fname
        ));
    }
    let work_dir = sdio_exe
        .parent()
        .ok_or_else(|| "Không xác định được thư mục chứa SDIO.".to_string())?;
    Command::new(sdio_exe)
        .current_dir(work_dir)
        .spawn()
        .map_err(|e| format!("Không khởi chạy được SDIO ({}): {e}", sdio_exe.display()))?;
    logger.info(format!(
        "Người dùng đã mở SDIO ngoại tuyến trên USB: {}",
        sdio_exe.display()
    ));
    Ok(())
}
