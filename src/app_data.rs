use crate::apps::{
    is_symlink_or_reparse_point, make_relative_path, parse_safe_relative_segments,
    path_is_within_case_insensitive, resolve_relative_to_manifest,
    verify_existing_path_inside_root,
};
use crate::logger::AppLogger;
use crate::models::{
    AppDataBackupFailure, AppDataBackupResult, AppDataCategory, AppDataManifest,
    AppDataManifestItem, AppDataRestorePreviewItem, AppDataRestoreResult, AppDataSourceCandidate,
};
use chrono::Local;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const BLOCKED_PATH_MARKERS: &[&str] = &[
    r"google\chrome",
    r"microsoft\edge",
    r"mozilla\firefox",
    r"bravesoftware\brave-browser",
    r"opera software",
    "login data",
    "web data",
    "cookies",
    "network\\cookies",
    "session storage",
    "local storage",
    "tokencache",
    "microsoft\\credentials",
    "microsoft\\vault",
];

const BLOCKED_ZALO_SAFE_MARKERS: &[&str] = &[
    r"google\chrome",
    r"microsoft\edge",
    r"mozilla\firefox",
    r"bravesoftware\brave-browser",
    r"opera software",
    "login data",
    "web data",
    "cookies",
    "network\\cookies",
    "tokencache",
    "microsoft\\credentials",
    "microsoft\\vault",
];

pub fn is_blocked_app_data_path(path: &Path) -> bool {
    let lower = path
        .to_string_lossy()
        .replace('/', "\\")
        .to_ascii_lowercase();
    BLOCKED_PATH_MARKERS.iter().any(|m| lower.contains(m))
}

pub fn is_blocked_zalo_installer_path(path: &Path) -> bool {
    let lower = path
        .to_string_lossy()
        .replace('/', "\\")
        .to_ascii_lowercase();
    lower.contains(r"\programs\zalo") || lower.ends_with(r"\programs\zalo")
}

fn is_blocked_for_preset(path: &Path, preset_key: &str) -> bool {
    if is_blocked_zalo_installer_path(path) {
        return true;
    }
    if preset_key == "zalo_user_data" {
        let lower = path
            .to_string_lossy()
            .replace('/', "\\")
            .to_ascii_lowercase();
        BLOCKED_ZALO_SAFE_MARKERS.iter().any(|m| lower.contains(m))
    } else {
        is_blocked_app_data_path(path)
    }
}

pub fn format_human_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn measure_candidate_size(src: &Path, preset_key: &str) -> (usize, u64) {
    if is_symlink_or_reparse_point(src) {
        return (0, 0);
    }
    let Ok(meta) = fs::symlink_metadata(src) else {
        return (0, 0);
    };
    if meta.is_file() {
        return (1, meta.len());
    }
    if !meta.is_dir() {
        return (0, 0);
    }
    let Ok(root_canon) = fs::canonicalize(src) else {
        return (0, 0);
    };
    measure_dir_recursive(src, preset_key, &root_canon)
}

fn measure_dir_recursive(dir: &Path, preset_key: &str, root_canon: &Path) -> (usize, u64) {
    let Ok(entries) = fs::read_dir(dir) else {
        return (0, 0);
    };
    let mut files = 0usize;
    let mut bytes = 0u64;
    for entry in entries.flatten() {
        let path = entry.path();
        if is_symlink_or_reparse_point(&path) {
            continue;
        }
        let fname = entry.file_name().to_string_lossy().to_string();
        if should_skip_transient_subentry(preset_key, &fname)
            || is_blocked_for_preset(&path, preset_key)
        {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        let Ok(canon) = fs::canonicalize(&path) else {
            continue;
        };
        if !path_is_within_case_insensitive(&canon, root_canon) {
            continue;
        }
        if meta.is_dir() {
            let (f, b) = measure_dir_recursive(&path, preset_key, root_canon);
            files += f;
            bytes += b;
        } else if meta.is_file() {
            files += 1;
            bytes += meta.len();
        }
    }
    (files, bytes)
}

pub fn default_zalo_user_data_dir(profile_root: &Path) -> Option<PathBuf> {
    let dir = profile_root
        .join("AppData")
        .join("Roaming")
        .join("ZaloData");
    if dir.is_dir() && !is_symlink_or_reparse_point(&dir) {
        Some(dir)
    } else {
        None
    }
}

pub fn scan_app_data_presets(profile_root: &Path) -> Vec<AppDataSourceCandidate> {
    let specs: [(&str, &str, &str); 6] = [
        (
            "powertoys",
            "Microsoft PowerToys",
            r"AppData\Local\Microsoft\PowerToys",
        ),
        (
            "fastfetch",
            "Fastfetch (.config/fastfetch)",
            r".config\fastfetch",
        ),
        (
            "fastfetch_appdata",
            "Fastfetch (AppData/Roaming)",
            r"AppData\Roaming\fastfetch",
        ),
        (
            "powershell_core",
            "PowerShell 7+ (Documents/PowerShell)",
            r"Documents\PowerShell",
        ),
        (
            "windows_powershell",
            "Windows PowerShell 5.1 (Documents/WindowsPowerShell)",
            r"Documents\WindowsPowerShell",
        ),
        (
            "windows_terminal",
            "Windows Terminal (LocalState)",
            r"AppData\Local\Packages\Microsoft.WindowsTerminal_8wekyb3d8bbwe\LocalState",
        ),
    ];

    let mut out = Vec::new();
    for (key, name, rel) in specs {
        let src = profile_root.join(rel);
        let exists = src.exists();
        let (fc, sz) = if exists {
            let (f, b) = measure_candidate_size(&src, key);
            (Some(f), Some(b))
        } else {
            (None, None)
        };
        out.push(AppDataSourceCandidate {
            id: format!("preset:{key}"),
            preset_key: key.to_string(),
            name: name.to_string(),
            category: AppDataCategory::AppConfig,
            is_dir: true,
            source_path: src.to_string_lossy().to_string(),
            target_rel_to_profile: rel.replace('\\', "/"),
            exists,
            size_bytes: sz,
            file_count: fc,
        });
    }

    let wt_preview = profile_root
        .join(r"AppData\Local\Packages\Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe\LocalState");
    if wt_preview.exists() {
        let (f, b) = measure_candidate_size(&wt_preview, "windows_terminal_preview");
        out.push(AppDataSourceCandidate {
            id: "preset:windows_terminal_preview".to_string(),
            preset_key: "windows_terminal_preview".to_string(),
            name: "Windows Terminal Preview (LocalState)".to_string(),
            category: AppDataCategory::AppConfig,
            is_dir: true,
            source_path: wt_preview.to_string_lossy().to_string(),
            target_rel_to_profile:
                "AppData/Local/Packages/Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe/LocalState"
                    .to_string(),
            exists: true,
            size_bytes: Some(b),
            file_count: Some(f),
        });
    }

    out
}

pub fn make_zalo_data_candidate(
    path: &Path,
    profile_root: Option<&Path>,
) -> Result<AppDataSourceCandidate, String> {
    if is_blocked_zalo_installer_path(path) {
        return Err(
            "Từ chối sao lưu thư mục bộ cài Zalo (%LocalAppData%\\Programs\\Zalo). Chỉ chọn vùng dữ liệu người dùng như %AppData%\\ZaloData hoặc thư mục lưu dữ liệu Zalo tùy chỉnh."
                .to_string(),
        );
    }
    if is_blocked_for_preset(path, "zalo_user_data") {
        return Err(
            "Từ chối: Đường dẫn thuộc vùng trình duyệt hoặc khóa bảo mật bị chặn.".to_string(),
        );
    }
    if !path.exists() {
        return Err(format!(
            "Thư mục dữ liệu Zalo không tồn tại: {}",
            path.display()
        ));
    }
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "ZaloData".to_string());
    let target_rel = if let Some(prof) = profile_root {
        let rel = make_relative_path(prof, path);
        if !rel.starts_with("..") && !Path::new(&rel).is_absolute() {
            rel
        } else {
            format!("AppData/Roaming/{name}")
        }
    } else {
        format!("AppData/Roaming/{name}")
    };
    let (fc, sz) = measure_candidate_size(path, "zalo_user_data");
    Ok(AppDataSourceCandidate {
        id: format!("zalo:{}", path.to_string_lossy()),
        preset_key: "zalo_user_data".to_string(),
        name: format!("Zalo User Data ({name})"),
        category: AppDataCategory::AppConfig,
        is_dir: path.is_dir(),
        source_path: path.to_string_lossy().to_string(),
        target_rel_to_profile: target_rel,
        exists: true,
        size_bytes: Some(sz),
        file_count: Some(fc),
    })
}

pub fn make_custom_candidate(
    path: &Path,
    profile_root: Option<&Path>,
    category: AppDataCategory,
) -> Result<AppDataSourceCandidate, String> {
    if is_blocked_zalo_installer_path(path) {
        return Err(
            "Từ chối sao lưu thư mục bộ cài Zalo (%LocalAppData%\\Programs\\Zalo). Chỉ chọn vùng dữ liệu người dùng như %AppData%\\ZaloData hoặc thư mục lưu tùy chỉnh."
                .to_string(),
        );
    }
    if is_blocked_app_data_path(path) {
        return Err(
            "Từ chối sao lưu: FastRestore bỏ qua dữ liệu Chrome, Edge, trình duyệt và bộ nhớ đệm phiên đăng nhập/token."
                .to_string(),
        );
    }
    if !path.exists() {
        return Err(format!("Đường dẫn không tồn tại: {}", path.display()));
    }

    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "CustomItem".to_string());

    let preset_key = if category == AppDataCategory::ReferenceDoc {
        "reference_doc".to_string()
    } else {
        "custom".to_string()
    };

    let target_rel = if category == AppDataCategory::ReferenceDoc {
        format!("Documents/FastRestore_Docs/{name}")
    } else if let Some(prof) = profile_root {
        let rel = make_relative_path(prof, path);
        if !rel.starts_with("..") && !Path::new(&rel).is_absolute() {
            rel
        } else {
            format!("Documents/FastRestore_Custom/{name}")
        }
    } else {
        format!("Documents/FastRestore_Custom/{name}")
    };

    let (fc, sz) = measure_candidate_size(path, &preset_key);

    Ok(AppDataSourceCandidate {
        id: format!("custom:{}", path.to_string_lossy()),
        preset_key,
        name,
        category,
        is_dir: path.is_dir(),
        source_path: path.to_string_lossy().to_string(),
        target_rel_to_profile: target_rel,
        exists: true,
        size_bytes: Some(sz),
        file_count: Some(fc),
    })
}

fn should_skip_transient_subentry(preset_key: &str, name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "logs"
            | "crashdumps"
            | "cache"
            | "code cache"
            | "gpucache"
            | "dawncache"
            | "dawngraphitecache"
            | "dawnwebgpucache"
            | "temp"
    ) {
        return true;
    }
    if preset_key == "powertoys"
        && (lower == "backup" || lower.ends_with(".log") || lower.ends_with(".cli-lock"))
    {
        return true;
    }
    false
}

pub fn candidate_is_zalo_data(c: &AppDataSourceCandidate) -> bool {
    let lower_src = c.source_path.to_ascii_lowercase();
    c.preset_key == "zalo_user_data"
        || lower_src.contains("zalodata")
        || c.name.to_ascii_lowercase().contains("zalo")
}

#[cfg(windows)]
pub fn find_running_zalo_pids() -> Vec<u32> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut pids = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return pids;
        }
        let mut pe: PROCESSENTRY32W = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                let end = pe.szExeFile.iter().position(|&c| c == 0).unwrap_or(0);
                let exe = String::from_utf16_lossy(&pe.szExeFile[..end]).to_ascii_lowercase();
                if matches!(exe.as_str(), "zalo.exe" | "zalocall.exe" | "zalocap.exe") {
                    pids.push(pe.th32ProcessID);
                }
                if Process32NextW(snap, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    pids
}

#[cfg(not(windows))]
pub fn find_running_zalo_pids() -> Vec<u32> {
    Vec::new()
}

#[cfg(windows)]
pub fn terminate_zalo_processes() -> Result<usize, String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, TerminateProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    };

    let pids = find_running_zalo_pids();
    if pids.is_empty() {
        return Ok(0);
    }
    let mut terminated = 0usize;
    unsafe {
        for pid in pids {
            let h = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, pid);
            if !h.is_null() {
                if TerminateProcess(h, 0) != 0 {
                    WaitForSingleObject(h, 2000);
                    terminated += 1;
                }
                CloseHandle(h);
            }
        }
    }
    if !find_running_zalo_pids().is_empty() {
        return Err(
            "Một số tiến trình Zalo vẫn đang chạy (có thể cần thoát thủ công trên khay hệ thống)."
                .to_string(),
        );
    }
    Ok(terminated)
}

#[cfg(not(windows))]
pub fn terminate_zalo_processes() -> Result<usize, String> {
    Ok(0)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CopyDirection {
    Backup,
    Restore,
}

fn cleanup_path(path: &Path) {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    if is_symlink_or_reparse_point(path) || !meta.is_dir() {
        let _ = fs::remove_dir(path).or_else(|_| fs::remove_file(path));
    } else {
        let _ = fs::remove_dir_all(path);
    }
}

fn ensure_contained_parent_dirs(root: &Path, rel_path: &str) -> Result<PathBuf, String> {
    let segs = parse_safe_relative_segments(rel_path)?;
    if fs::symlink_metadata(root).is_err() {
        return Err(format!("Thư mục gốc không tồn tại: {}", root.display()));
    }
    if is_symlink_or_reparse_point(root) {
        return Err(format!(
            "Từ chối gốc là symlink hoặc junction: {}",
            root.display()
        ));
    }
    let canon_root = fs::canonicalize(root)
        .map_err(|e| format!("Không xác thực được thư mục gốc {}: {e}", root.display()))?;

    let mut cur = root.to_path_buf();
    let parent_count = segs.len().saturating_sub(1);
    for seg in &segs[..parent_count] {
        cur.push(seg);
        if fs::symlink_metadata(&cur).is_ok() {
            if is_symlink_or_reparse_point(&cur) {
                return Err(format!(
                    "Từ chối đi qua symlink hoặc junction ở thư mục cha: {}",
                    cur.display()
                ));
            }
        } else {
            fs::create_dir(&cur)
                .map_err(|e| format!("Không tạo được thư mục cha {}: {e}", cur.display()))?;
        }
        let canon_cur = fs::canonicalize(&cur)
            .map_err(|e| format!("Không xác thực được thư mục cha {}: {e}", cur.display()))?;
        if !path_is_within_case_insensitive(&canon_cur, &canon_root) {
            return Err(format!(
                "Thư mục cha vượt phạm vi gốc cho phép: {}",
                cur.display()
            ));
        }
    }
    Ok(cur)
}

fn unique_sibling_path(parent: &Path, leaf: &str, suffix: &str, hidden_prefix: bool) -> PathBuf {
    let base_name = if hidden_prefix {
        format!(".{leaf}.{suffix}")
    } else {
        format!("{leaf}.{suffix}")
    };
    let mut cand = parent.join(&base_name);
    let mut counter = 1usize;
    while fs::symlink_metadata(&cand).is_ok() {
        let next_name = format!("{base_name}-{counter}");
        cand = parent.join(next_name);
        counter += 1;
    }
    cand
}

fn translate_copy_error(path: &Path, preset_key: &str, err: std::io::Error) -> String {
    let raw = err.raw_os_error();
    let is_lock = raw == Some(32) || raw == Some(33);
    if is_lock || err.kind() == std::io::ErrorKind::PermissionDenied {
        if preset_key == "powertoys" {
            return format!(
                "Tệp cấu hình thật đang bị khóa ({}): Thoát PowerToys rồi thử lại.",
                path.display()
            );
        }
        if preset_key == "zalo_user_data" {
            return format!(
                "Tệp dữ liệu Zalo đang bị khóa ({}): Thoát Zalo rồi thử lại.",
                path.display()
            );
        }
        if is_lock {
            return format!(
                "Tệp nguồn đang bị tiến trình khác khóa ({}): hãy đóng ứng dụng đang mở rồi thử lại ({err}).",
                path.display()
            );
        }
    }
    format!("Lỗi chép {}: {err}", path.display())
}

fn copy_file_checked_lock(src: &Path, dst: &Path, preset_key: &str) -> Result<u64, String> {
    let mut reader = fs::File::open(src).map_err(|e| translate_copy_error(src, preset_key, e))?;
    let mut writer = fs::File::create(dst).map_err(|e| {
        let _ = fs::remove_file(dst);
        format!("Không tạo được tệp đích {}: {e}", dst.display())
    })?;
    match std::io::copy(&mut reader, &mut writer) {
        Ok(copied) => {
            writer.flush().map_err(|e| {
                let _ = fs::remove_file(dst);
                format!("Lỗi ghi bộ đệm tệp đích {}: {e}", dst.display())
            })?;
            Ok(copied)
        }
        Err(e) => {
            drop(writer);
            let _ = fs::remove_file(dst);
            Err(translate_copy_error(src, preset_key, e))
        }
    }
}

fn copy_dir_filtered(
    src: &Path,
    dst: &Path,
    preset_key: &str,
    src_root_canon: &Path,
    dst_root_canon: &Path,
    direction: CopyDirection,
) -> Result<(usize, u64), String> {
    if is_symlink_or_reparse_point(src) {
        return Err(format!(
            "Từ chối sao chép qua symlink hoặc junction: {}",
            src.display()
        ));
    }
    let canon_src = fs::canonicalize(src)
        .map_err(|e| format!("Không xác thực được thư mục nguồn {}: {e}", src.display()))?;
    if !path_is_within_case_insensitive(&canon_src, src_root_canon) {
        return Err(format!(
            "Thư mục nguồn vượt ra ngoài phạm vi gốc: {}",
            src.display()
        ));
    }
    if is_blocked_for_preset(src, preset_key) || is_blocked_for_preset(&canon_src, preset_key) {
        return Err(format!(
            "Từ chối vùng dữ liệu trình duyệt/bộ cài/phiên đăng nhập bị chặn: {}",
            src.display()
        ));
    }

    if fs::symlink_metadata(dst).is_ok() && is_symlink_or_reparse_point(dst) {
        return Err(format!(
            "Từ chối ghi qua symlink hoặc junction tại đích: {}",
            dst.display()
        ));
    }
    fs::create_dir_all(dst)
        .map_err(|e| format!("Không tạo được thư mục đích {}: {e}", dst.display()))?;
    let canon_dst = fs::canonicalize(dst)
        .map_err(|e| format!("Không xác thực được thư mục đích {}: {e}", dst.display()))?;
    if !path_is_within_case_insensitive(&canon_dst, dst_root_canon) {
        return Err(format!(
            "Thư mục đích vượt ra ngoài phạm vi cho phép: {}",
            dst.display()
        ));
    }

    let mut files = 0usize;
    let mut bytes = 0u64;

    let entries =
        fs::read_dir(src).map_err(|e| format!("Không đọc được thư mục {}: {e}", src.display()))?;
    for entry_res in entries {
        let entry =
            entry_res.map_err(|e| format!("Lỗi đọc mục con trong {}: {e}", src.display()))?;
        let path = entry.path();
        let fname = entry.file_name().to_string_lossy().to_string();
        if fname.is_empty()
            || fname == "."
            || fname == ".."
            || fname.contains(['/', '\\', ':', '\0'])
        {
            return Err(format!(
                "Tên mục con không hợp lệ trong {}: '{fname}'",
                src.display()
            ));
        }

        let meta = fs::symlink_metadata(&path)
            .map_err(|e| format!("Không đọc được metadata {}: {e}", path.display()))?;

        if is_symlink_or_reparse_point(&path) {
            if direction == CopyDirection::Restore {
                return Err(format!(
                    "Phát hiện symlink/junction trong dữ liệu sao lưu tại {}; từ chối khôi phục.",
                    path.display()
                ));
            }
            continue;
        }

        if is_blocked_for_preset(&path, preset_key)
            || should_skip_transient_subentry(preset_key, &fname)
        {
            continue;
        }

        let canon_child = fs::canonicalize(&path)
            .map_err(|e| format!("Không xác thực được mục con {}: {e}", path.display()))?;
        if !path_is_within_case_insensitive(&canon_child, src_root_canon) {
            if direction == CopyDirection::Restore {
                return Err(format!(
                    "Mục con vượt ra ngoài thư mục backup: {}",
                    path.display()
                ));
            }
            continue;
        }
        if is_blocked_for_preset(&canon_child, preset_key) {
            continue;
        }

        let target = dst.join(&fname);
        if fs::symlink_metadata(&target).is_ok() && is_symlink_or_reparse_point(&target) {
            return Err(format!(
                "Từ chối ghi đè symlink/junction tại đích: {}",
                target.display()
            ));
        }

        if meta.is_dir() {
            let (f, b) = copy_dir_filtered(
                &path,
                &target,
                preset_key,
                src_root_canon,
                dst_root_canon,
                direction,
            )?;
            files += f;
            bytes += b;
        } else if meta.is_file() {
            let copied = copy_file_checked_lock(&path, &target, preset_key)?;
            files += 1;
            bytes += copied;
        }
    }
    Ok((files, bytes))
}

fn copy_single_candidate_to_dir(
    cand: &AppDataSourceCandidate,
    output_dir: &Path,
    out_root_canon: &Path,
    rel_dir: &str,
    src: &Path,
    src_meta: &fs::Metadata,
    src_canon: &Path,
) -> Result<(usize, u64), String> {
    let dst = resolve_relative_to_manifest(output_dir, rel_dir)?;
    if src_meta.is_dir() {
        copy_dir_filtered(
            src,
            &dst,
            &cand.preset_key,
            src_canon,
            out_root_canon,
            CopyDirection::Backup,
        )
    } else {
        ensure_contained_parent_dirs(output_dir, rel_dir)?;
        let sz = copy_file_checked_lock(src, &dst, &cand.preset_key)?;
        Ok((1, sz))
    }
}

pub fn backup_app_data(
    candidates: &[AppDataSourceCandidate],
    output_dir: &Path,
    source_username: &str,
    source_partition: &str,
    logger: &AppLogger,
) -> Result<AppDataBackupResult, String> {
    let probe = crate::usb_rescue::probe_directory_writable(output_dir);
    if !probe.writable {
        return Err(probe.guidance);
    }
    fs::create_dir_all(output_dir)
        .map_err(|e| format!("Không tạo được thư mục sao lưu Dữ liệu app: {e}"))?;
    let out_root_canon = fs::canonicalize(output_dir)
        .map_err(|e| format!("Không xác thực được thư mục lưu backup: {e}"))?;

    let mut manifest_items = Vec::new();
    let mut skipped_messages = Vec::new();
    let mut failed_items = Vec::new();
    let mut total_files = 0usize;
    let mut total_bytes = 0u64;
    let total = candidates.len().max(1);

    for (idx, cand) in candidates.iter().enumerate() {
        let src = PathBuf::from(&cand.source_path);
        if is_symlink_or_reparse_point(&src) {
            skipped_messages.push(format!(
                "Bỏ qua {} (là symlink hoặc junction).",
                cand.source_path
            ));
            continue;
        }
        let Ok(src_meta) = fs::symlink_metadata(&src) else {
            skipped_messages.push(format!("Không tồn tại: {}", cand.source_path));
            continue;
        };
        let Ok(src_canon) = fs::canonicalize(&src) else {
            skipped_messages.push(format!("Không thể xác thực: {}", cand.source_path));
            continue;
        };
        if is_blocked_for_preset(&src, &cand.preset_key)
            || is_blocked_for_preset(&src_canon, &cand.preset_key)
        {
            skipped_messages.push(format!(
                "Bỏ qua {} (thuộc vùng Chrome/Edge/bộ cài/phiên đăng nhập bị chặn).",
                cand.source_path
            ));
            continue;
        }

        let folder_tag: String = cand
            .preset_key
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let leaf = src
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("item_{idx}"));
        let rel_group_dir = format!("items/{idx:02}_{folder_tag}");
        let rel_dir = format!("{rel_group_dir}/{leaf}");

        match copy_single_candidate_to_dir(
            cand,
            output_dir,
            &out_root_canon,
            &rel_dir,
            &src,
            &src_meta,
            &src_canon,
        ) {
            Ok((fc, sz)) => {
                total_files += fc;
                total_bytes += sz;
                let pct = (((idx + 1) * 100) / total) as u8;
                logger.progress(
                    "app_data_backup",
                    pct,
                    format!("Đã sao lưu {} ({fc} tệp)", cand.name),
                );

                manifest_items.push(AppDataManifestItem {
                    id: cand.id.clone(),
                    preset_key: cand.preset_key.clone(),
                    name: cand.name.clone(),
                    category: cand.category.clone(),
                    is_dir: cand.is_dir,
                    rel_backup_path: rel_dir,
                    target_rel_to_profile: cand.target_rel_to_profile.clone(),
                    original_source_path: cand.source_path.clone(),
                    file_count: fc,
                    size_bytes: sz,
                });
            }
            Err(err) => {
                if let Ok(item_group_abs) = resolve_relative_to_manifest(output_dir, &rel_group_dir)
                {
                    cleanup_path(&item_group_abs);
                }
                let warn_msg = format!("Lỗi '{}': {err}", cand.name);
                logger.warn(&warn_msg);
                skipped_messages.push(warn_msg.clone());
                failed_items.push(AppDataBackupFailure {
                    id: cand.id.clone(),
                    name: cand.name.clone(),
                    source_path: cand.source_path.clone(),
                    reason: err,
                });
            }
        }
    }

    let manifest = AppDataManifest {
        schema_version: 2,
        created_at: Local::now().to_rfc3339(),
        source_username: source_username.to_string(),
        source_partition: source_partition.to_string(),
        excluded_note: "Đã loại trừ Chrome, Edge, bộ cài Zalo và tệp khóa *.cli-lock.".to_string(),
        items: manifest_items.clone(),
    };

    let manifest_path = output_dir.join("app-data-manifest.json");
    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Lỗi tuần tự hóa app-data-manifest.json: {e}"))?;
    fs::write(&manifest_path, json)
        .map_err(|e| format!("Không ghi được app-data-manifest.json: {e}"))?;

    let failed_count = failed_items.len();
    Ok(AppDataBackupResult {
        output_dir: output_dir.to_string_lossy().to_string(),
        manifest_path: manifest_path.to_string_lossy().to_string(),
        copied_items: manifest_items.len(),
        failed_count,
        partial_success: failed_count > 0,
        total_files,
        total_bytes,
        skipped_messages,
        failed_items,
    })
}

pub fn load_app_data_manifest(
    manifest_path: &Path,
    target_profile_root: &Path,
) -> Result<(AppDataManifest, Vec<AppDataRestorePreviewItem>), String> {
    let raw = fs::read_to_string(manifest_path)
        .map_err(|e| format!("Không đọc được app-data-manifest.json: {e}"))?;
    let manifest: AppDataManifest = serde_json::from_str(&raw)
        .map_err(|e| format!("app-data-manifest.json sai định dạng: {e}"))?;

    let base_dir = manifest_path.parent().unwrap_or_else(|| Path::new("."));
    let mut previews = Vec::with_capacity(manifest.items.len());
    for item in &manifest.items {
        let src = resolve_relative_to_manifest(base_dir, &item.rel_backup_path).map_err(|e| {
            format!(
                "Mục '{}' có relBackupPath không hợp lệ ('{}'): {e}",
                item.name, item.rel_backup_path
            )
        })?;
        let src_exists = fs::symlink_metadata(&src).is_ok();
        if src_exists {
            verify_existing_path_inside_root(&src, base_dir).map_err(|e| {
                format!(
                    "Mục '{}' có nguồn sao lưu vượt phạm vi hoặc qua symlink/junction: {e}",
                    item.name
                )
            })?;
        }

        let dst = resolve_relative_to_manifest(target_profile_root, &item.target_rel_to_profile)
            .map_err(|e| {
                format!(
                    "Mục '{}' có targetRelToProfile không hợp lệ ('{}'): {e}",
                    item.name, item.target_rel_to_profile
                )
            })?;

        if is_blocked_for_preset(&src, &item.preset_key)
            || is_blocked_for_preset(&dst, &item.preset_key)
        {
            return Err(format!(
                "Từ chối mục '{}' vì trỏ tới vùng Chrome/Edge/bộ cài/phiên đăng nhập bị chặn.",
                item.name
            ));
        }

        let target_exists = fs::symlink_metadata(&dst).is_ok();
        previews.push(AppDataRestorePreviewItem {
            item: item.clone(),
            backup_root_dir: base_dir.to_string_lossy().to_string(),
            target_profile_root: target_profile_root.to_string_lossy().to_string(),
            backup_abs_path: src.to_string_lossy().to_string(),
            backup_exists: src_exists,
            target_dest_path: dst.to_string_lossy().to_string(),
            target_already_exists: target_exists,
        });
    }

    Ok((manifest, previews))
}

fn restore_single_item_with_swapper<F>(
    preview: &AppDataRestorePreviewItem,
    stamp: &str,
    idx: usize,
    swapper: &F,
) -> Result<(bool, PathBuf, Option<PathBuf>), String>
where
    F: Fn(&Path, &Path) -> Result<(), String>,
{
    if preview.backup_root_dir.trim().is_empty() || preview.target_profile_root.trim().is_empty() {
        return Err(format!(
            "Thiếu ranh giới backup hoặc hồ sơ đích khi phục hồi '{}'.",
            preview.item.name
        ));
    }

    let backup_root = Path::new(&preview.backup_root_dir);
    let profile_root = Path::new(&preview.target_profile_root);
    if !backup_root.is_dir() {
        return Err(format!(
            "Thư mục backup không tồn tại: {}",
            backup_root.display()
        ));
    }
    if !profile_root.is_dir() {
        return Err(format!(
            "Thư mục hồ sơ đích không tồn tại: {}",
            profile_root.display()
        ));
    }

    // Re-validate containment and symlinks/junctions strictly at copy time
    let src = resolve_relative_to_manifest(backup_root, &preview.item.rel_backup_path)?;
    let src_canon = verify_existing_path_inside_root(&src, backup_root)?;
    let dst = resolve_relative_to_manifest(profile_root, &preview.item.target_rel_to_profile)?;

    if is_blocked_for_preset(&src, &preview.item.preset_key)
        || is_blocked_for_preset(&src_canon, &preview.item.preset_key)
        || is_blocked_for_preset(&dst, &preview.item.preset_key)
    {
        return Err(format!(
            "Từ chối vùng Chrome/Edge/bộ cài/phiên đăng nhập bị chặn: {}",
            dst.display()
        ));
    }

    let parent = ensure_contained_parent_dirs(profile_root, &preview.item.target_rel_to_profile)?;
    if fs::symlink_metadata(&dst).is_ok() && is_symlink_or_reparse_point(&dst) {
        return Err(format!(
            "Từ chối ghi đè qua symlink/junction tại đích: {}",
            dst.display()
        ));
    }

    let leaf = dst
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .ok_or_else(|| format!("Đường dẫn đích thiếu tên mục cuối: {}", dst.display()))?;
    let staging = unique_sibling_path(
        &parent,
        &leaf,
        &format!("fastrestore-stage-{stamp}-{idx}-{}", std::process::id()),
        true,
    );

    // Phase 1: Copy into temporary staging sibling inside destination parent first
    let src_meta = fs::symlink_metadata(&src)
        .map_err(|e| format!("Không đọc được metadata nguồn {}: {e}", src.display()))?;
    let stage_res = if src_meta.is_dir() {
        fs::create_dir_all(&staging)
            .map_err(|e| format!("Không tạo được thư mục tạm {}: {e}", staging.display()))
            .and_then(|_| {
                let stage_canon = fs::canonicalize(&staging).map_err(|e| {
                    format!("Không xác thực được thư mục tạm {}: {e}", staging.display())
                })?;
                copy_dir_filtered(
                    &src,
                    &staging,
                    &preview.item.preset_key,
                    &src_canon,
                    &stage_canon,
                    CopyDirection::Restore,
                )
                .map(|_| ())
            })
    } else if src_meta.is_file() {
        fs::copy(&src, &staging)
            .map(|_| ())
            .map_err(|e| format!("Lỗi chép {} vào tệp tạm: {e}", src.display()))
    } else {
        Err(format!(
            "Nguồn không phải tệp hoặc thư mục hợp lệ: {}",
            src.display()
        ))
    };

    if let Err(err) = stage_res {
        cleanup_path(&staging);
        return Err(format!(
            "Chép dữ liệu tạm thất bại (dữ liệu đích giữ nguyên): {err}"
        ));
    }

    // Phase 2: Move existing target to .bak, then swap staging -> dst; rollback .bak on swap error
    if fs::symlink_metadata(&dst).is_ok() {
        let bak = unique_sibling_path(&parent, &leaf, &format!("bak-{stamp}"), false);
        if let Err(e) = fs::rename(&dst, &bak) {
            cleanup_path(&staging);
            return Err(format!(
                "Không thể tạo bản dự phòng .bak cho {} trước khi thay thế: {e}",
                dst.display()
            ));
        }
        if let Err(swap_err) = swapper(&staging, &dst) {
            let rb_note = match fs::rename(&bak, &dst) {
                Ok(()) => format!(
                    "đã tự động hoàn tác bản gốc từ {} về {}",
                    bak.display(),
                    dst.display()
                ),
                Err(rb_err) => format!(
                    "CẢNH BÁO: hoàn tác từ {} thất bại ({rb_err})",
                    bak.display()
                ),
            };
            cleanup_path(&staging);
            return Err(format!(
                "Thay thế dữ liệu tạm vào {} thất bại ({swap_err}); {rb_note}",
                dst.display()
            ));
        }
        Ok((true, dst, Some(bak)))
    } else {
        if let Err(swap_err) = swapper(&staging, &dst) {
            cleanup_path(&staging);
            return Err(format!(
                "Không thể di chuyển dữ liệu tạm vào {}: {swap_err}",
                dst.display()
            ));
        }
        Ok((false, dst, None))
    }
}

pub fn restore_app_data_items(
    items: &[AppDataRestorePreviewItem],
    logger: &AppLogger,
) -> Result<AppDataRestoreResult, String> {
    let mut restored_count = 0usize;
    let mut failed_count = 0usize;
    let mut backup_created_count = 0usize;
    let mut messages = Vec::new();
    let stamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let total = items.len().max(1);
    let swapper = |from: &Path, to: &Path| -> Result<(), String> {
        fs::rename(from, to)
            .map_err(|e| format!("rename {} -> {} lỗi: {e}", from.display(), to.display()))
    };

    for (idx, preview) in items.iter().enumerate() {
        match restore_single_item_with_swapper(preview, &stamp, idx, &swapper) {
            Ok((bak_created, dst, bak_opt)) => {
                restored_count += 1;
                if bak_created {
                    backup_created_count += 1;
                }
                if let Some(bak) = bak_opt {
                    messages.push(format!(
                        "Đã khôi phục {} -> {} (bản cũ: {})",
                        preview.item.name,
                        dst.display(),
                        bak.display()
                    ));
                } else {
                    messages.push(format!(
                        "Đã khôi phục {} -> {}",
                        preview.item.name,
                        dst.display()
                    ));
                }
            }
            Err(err) => {
                failed_count += 1;
                messages.push(format!("Lỗi khôi phục {}: {err}", preview.item.name));
            }
        }
        let pct = (((idx + 1) * 100) / total) as u8;
        logger.progress(
            "app_data_restore",
            pct,
            format!("Xong {}", preview.item.name),
        );
    }

    Ok(AppDataRestoreResult {
        restored_count,
        failed_count,
        backup_created_count,
        messages,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{AppDataCategory, AppDataManifestItem};
    use tempfile::TempDir;

    #[test]
    fn test_rollback_restores_bak_when_swap_fails() {
        let tmp = TempDir::new().unwrap();
        let backup_root = tmp.path().join("Backup");
        let profile_root = tmp.path().join("Profile");
        let src_dir = backup_root
            .join("items")
            .join("00_powertoys")
            .join("PowerToys");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(src_dir.join("settings.json"), r#"{"theme":"new"}"#).unwrap();

        let dst_dir = profile_root
            .join("AppData")
            .join("Local")
            .join("Microsoft")
            .join("PowerToys");
        fs::create_dir_all(&dst_dir).unwrap();
        fs::write(dst_dir.join("settings.json"), r#"{"theme":"original"}"#).unwrap();

        let preview = AppDataRestorePreviewItem {
            item: AppDataManifestItem {
                id: "preset:powertoys".to_string(),
                preset_key: "powertoys".to_string(),
                name: "Microsoft PowerToys".to_string(),
                category: AppDataCategory::AppConfig,
                is_dir: true,
                rel_backup_path: "items/00_powertoys/PowerToys".to_string(),
                target_rel_to_profile: "AppData/Local/Microsoft/PowerToys".to_string(),
                original_source_path: String::new(),
                file_count: 1,
                size_bytes: 15,
            },
            backup_root_dir: backup_root.to_string_lossy().to_string(),
            target_profile_root: profile_root.to_string_lossy().to_string(),
            backup_abs_path: src_dir.to_string_lossy().to_string(),
            backup_exists: true,
            target_dest_path: dst_dir.to_string_lossy().to_string(),
            target_already_exists: true,
        };

        let failing_swap = |_from: &Path, _to: &Path| -> Result<(), String> {
            Err("simulated swap lock failure".to_string())
        };
        let err = restore_single_item_with_swapper(&preview, "20261128_180000", 0, &failing_swap)
            .unwrap_err();
        assert!(err.contains("tự động hoàn tác"));

        // Original destination directory and content must remain intact, no lingering staging/bak
        let current = fs::read_to_string(dst_dir.join("settings.json")).unwrap();
        assert!(current.contains("original"));
        let siblings: Vec<String> = fs::read_dir(dst_dir.parent().unwrap())
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(siblings, vec!["PowerToys".to_string()]);
    }
}
