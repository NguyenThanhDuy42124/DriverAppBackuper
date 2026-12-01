use crate::elevation::{is_elevated, run_elevated_job};
use crate::logger::AppLogger;
use crate::models::{
    ElevatedJob, PathBackupSnapshot, PathPreviewItem, PathPreviewResult, PathPreviewStatus,
    PathScope, PathScopeSnapshot, PathWriteResult,
};
use chrono::Local;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(windows)]
use winreg::enums::{RegType, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};
#[cfg(windows)]
use winreg::{RegKey, RegValue};

pub fn default_undo_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("TEMP").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("FastRestore").join("undo")
}

pub fn split_path_entries(raw: &str) -> Vec<String> {
    raw.split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

pub fn normalize_for_compare(entry: &str) -> String {
    let expanded = expand_env_vars(entry);
    let mut cleaned = expanded.trim().replace('/', "\\");
    while cleaned.len() > 3 && cleaned.ends_with('\\') {
        cleaned.pop();
    }
    cleaned.to_ascii_lowercase()
}

pub fn expand_env_vars(input: &str) -> String {
    let env_map: Vec<(String, String)> = std::env::vars()
        .map(|(k, v)| (k.to_ascii_uppercase(), v))
        .collect();

    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if chars[i] == '%' {
            if let Some(end_rel) = chars[i + 1..].iter().position(|&c| c == '%') {
                let name: String = chars[i + 1..i + 1 + end_rel].iter().collect();
                if !name.is_empty() {
                    let up = name.to_ascii_uppercase();
                    if let Some((_, val)) = env_map.iter().find(|(k, _)| *k == up) {
                        out.push_str(val);
                        i += end_rel + 2;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

pub fn merge_path_entries(existing: &[String], to_add: &[String]) -> (Vec<String>, usize) {
    let mut result = Vec::with_capacity(existing.len() + to_add.len());
    let mut seen = HashSet::new();

    for entry in existing {
        let norm = normalize_for_compare(entry);
        if !norm.is_empty() && seen.insert(norm) {
            result.push(entry.clone());
        }
    }

    let mut added_count = 0;
    for entry in to_add {
        let trimmed = entry.trim();
        if trimmed.is_empty() {
            continue;
        }
        let norm = normalize_for_compare(trimmed);
        if seen.insert(norm) {
            result.push(trimmed.to_string());
            added_count += 1;
        }
    }

    (result, added_count)
}

pub fn resolve_target_reg_type_name(
    current_reg_type: &str,
    preferred_reg_type: Option<&str>,
    final_raw: &str,
) -> String {
    if final_raw.contains('%')
        || current_reg_type == "REG_EXPAND_SZ"
        || preferred_reg_type == Some("REG_EXPAND_SZ")
    {
        return "REG_EXPAND_SZ".to_string();
    }
    if preferred_reg_type == Some("REG_SZ") || current_reg_type == "REG_SZ" {
        return "REG_SZ".to_string();
    }
    "REG_EXPAND_SZ".to_string()
}

#[cfg(windows)]
fn decode_reg_string(val: &RegValue) -> String {
    if val.bytes.is_empty() {
        return String::new();
    }
    let mut words: Vec<u16> = val
        .bytes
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
fn encode_reg_string(s: &str, vtype: RegType) -> RegValue {
    let bytes: Vec<u8> = s
        .encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(|w| w.to_le_bytes())
        .collect();
    RegValue { bytes, vtype }
}

#[cfg(windows)]
fn reg_type_name(t: &RegType) -> String {
    match t {
        RegType::REG_EXPAND_SZ => "REG_EXPAND_SZ".to_string(),
        RegType::REG_SZ => "REG_SZ".to_string(),
        other => format!("{other:?}"),
    }
}

pub fn read_scope_path(scope: PathScope) -> Result<PathScopeSnapshot, String> {
    #[cfg(windows)]
    {
        let (root, subkey) = match scope {
            PathScope::User => (RegKey::predef(HKEY_CURRENT_USER), "Environment"),
            PathScope::System => (
                RegKey::predef(HKEY_LOCAL_MACHINE),
                r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
            ),
        };
        let key = root
            .open_subkey_with_flags(subkey, KEY_READ)
            .map_err(|e| format!("Không đọc được Registry PATH ({scope:?}): {e}"))?;

        match key.get_raw_value("Path") {
            Ok(raw_val) => {
                let raw_value = decode_reg_string(&raw_val);
                let entries = split_path_entries(&raw_value);
                Ok(PathScopeSnapshot {
                    scope,
                    raw_value,
                    reg_type: reg_type_name(&raw_val.vtype),
                    entries,
                })
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(PathScopeSnapshot {
                scope,
                raw_value: String::new(),
                reg_type: "REG_SZ".to_string(),
                entries: Vec::new(),
            }),
            Err(e) => Err(format!("Không đọc được giá trị Path ({scope:?}): {e}")),
        }
    }
    #[cfg(not(windows))]
    {
        Ok(PathScopeSnapshot {
            scope,
            raw_value: String::new(),
            reg_type: "REG_EXPAND_SZ".to_string(),
            entries: Vec::new(),
        })
    }
}

pub fn build_fresh_effective_path() -> Vec<String> {
    let mut entries = Vec::new();
    if let Ok(sys) = read_scope_path(PathScope::System) {
        entries.extend(sys.entries);
    }
    if let Ok(usr) = read_scope_path(PathScope::User) {
        entries.extend(usr.entries);
    }
    if entries.is_empty() {
        if let Ok(env_p) = std::env::var("PATH") {
            entries = split_path_entries(&env_p);
        }
    }
    entries
}

pub fn capture_path_snapshot() -> Result<PathBackupSnapshot, String> {
    let user_path = read_scope_path(PathScope::User)?;
    let system_path = read_scope_path(PathScope::System)?;
    Ok(PathBackupSnapshot {
        schema_version: 2,
        created_at: Local::now().to_rfc3339(),
        source_username: std::env::var("USERNAME").unwrap_or_default(),
        source_user_profile: std::env::var("USERPROFILE").unwrap_or_default(),
        user_path,
        system_path,
    })
}

pub fn save_path_backup(
    file_path: &Path,
    logger: &AppLogger,
) -> Result<PathBackupSnapshot, String> {
    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Không tạo được thư mục lưu PATH: {e}"))?;
    }
    let snapshot = capture_path_snapshot()?;
    let json = serde_json::to_string_pretty(&snapshot)
        .map_err(|e| format!("Lỗi tuần tự hóa PATH backup: {e}"))?;
    fs::write(file_path, json).map_err(|e| format!("Không ghi được file PATH backup: {e}"))?;

    logger.info(format!(
        "Đã sao lưu PATH (User: {} mục [{}], System: {} mục [{}]) ra {}",
        snapshot.user_path.entries.len(),
        snapshot.user_path.reg_type,
        snapshot.system_path.entries.len(),
        snapshot.system_path.reg_type,
        file_path.display()
    ));
    Ok(snapshot)
}

pub fn load_path_backup(file_path: &Path) -> Result<PathBackupSnapshot, String> {
    let raw = fs::read_to_string(file_path)
        .map_err(|e| format!("Không đọc được file sao lưu PATH: {e}"))?;
    serde_json::from_str::<PathBackupSnapshot>(&raw)
        .map_err(|e| format!("File sao lưu PATH sai định dạng: {e}"))
}

pub fn evaluate_preview_items(
    backup_entries: &[String],
    current_entries: &[String],
    source_user_profile: &str,
    target_user_profile: &str,
) -> Vec<PathPreviewItem> {
    evaluate_preview_with_exists(
        backup_entries,
        current_entries,
        source_user_profile,
        target_user_profile,
        |expanded| Path::new(expanded).exists(),
    )
}

pub fn evaluate_preview_with_exists<F>(
    backup_entries: &[String],
    current_entries: &[String],
    source_user_profile: &str,
    target_user_profile: &str,
    dir_exists: F,
) -> Vec<PathPreviewItem>
where
    F: Fn(&str) -> bool,
{
    let existing_norms: HashSet<String> = current_entries
        .iter()
        .map(|e| normalize_for_compare(e))
        .collect();

    let src_prof_clean = source_user_profile.trim().trim_end_matches('\\');
    let tgt_prof_clean = target_user_profile.trim().trim_end_matches('\\');
    let profile_changed = !src_prof_clean.is_empty()
        && !tgt_prof_clean.is_empty()
        && !src_prof_clean.eq_ignore_ascii_case(tgt_prof_clean);

    backup_entries
        .iter()
        .enumerate()
        .map(|(index, raw_entry)| {
            let expanded = expand_env_vars(raw_entry);
            let norm = normalize_for_compare(raw_entry);

            if existing_norms.contains(&norm) {
                return PathPreviewItem {
                    index,
                    raw_entry: raw_entry.clone(),
                    expanded_entry: expanded,
                    suggested_entry: None,
                    status: PathPreviewStatus::AlreadyPresent,
                    selected_by_default: false,
                    note: "Đã có sẵn trong PATH máy đích.".to_string(),
                };
            }

            if profile_changed
                && raw_entry.len() >= src_prof_clean.len()
                && raw_entry[..src_prof_clean.len()].eq_ignore_ascii_case(src_prof_clean)
            {
                let suffix = &raw_entry[src_prof_clean.len()..];
                let suggested_var = format!("%USERPROFILE%{suffix}");
                let suggested_expanded = format!("{tgt_prof_clean}{suffix}");
                let remapped_norm = normalize_for_compare(&suggested_expanded);

                if existing_norms.contains(&remapped_norm) {
                    return PathPreviewItem {
                        index,
                        raw_entry: raw_entry.clone(),
                        expanded_entry: expanded,
                        suggested_entry: Some(suggested_var),
                        status: PathPreviewStatus::AlreadyPresent,
                        selected_by_default: false,
                        note: "Đường dẫn tương ứng của user mới đã có trong PATH.".to_string(),
                    };
                }

                let remapped_exists = dir_exists(&suggested_expanded);
                let note = if remapped_exists {
                    format!("Thuộc user cũ ({src_prof_clean}); gợi ý đổi sang {suggested_var}.")
                } else {
                    format!(
                        "Thuộc user cũ ({src_prof_clean}) và thư mục đích chưa tồn tại; cần kiểm tra hoặc sửa đường dẫn."
                    )
                };
                return PathPreviewItem {
                    index,
                    raw_entry: raw_entry.clone(),
                    expanded_entry: expanded,
                    suggested_entry: Some(suggested_var),
                    status: PathPreviewStatus::NeedsRemap,
                    selected_by_default: remapped_exists,
                    note,
                };
            }

            if !dir_exists(&expanded) {
                return PathPreviewItem {
                    index,
                    raw_entry: raw_entry.clone(),
                    expanded_entry: expanded,
                    suggested_entry: None,
                    status: PathPreviewStatus::MissingDir,
                    selected_by_default: false,
                    note: "Thư mục chưa tồn tại trên máy đích (có thể do app chưa cài)."
                        .to_string(),
                };
            }

            PathPreviewItem {
                index,
                raw_entry: raw_entry.clone(),
                expanded_entry: expanded,
                suggested_entry: None,
                status: PathPreviewStatus::ReadyToAdd,
                selected_by_default: true,
                note: "Hợp lệ, sẵn sàng hợp nhất vào PATH.".to_string(),
            }
        })
        .collect()
}

pub fn preview_path_restore(
    scope: PathScope,
    backup: &PathBackupSnapshot,
) -> Result<PathPreviewResult, String> {
    let current = read_scope_path(scope.clone())?;
    let target_profile = std::env::var("USERPROFILE").unwrap_or_default();
    let backup_scope = match scope {
        PathScope::User => &backup.user_path,
        PathScope::System => &backup.system_path,
    };

    let items = evaluate_preview_items(
        &backup_scope.entries,
        &current.entries,
        &backup.source_user_profile,
        &target_profile,
    );

    Ok(PathPreviewResult {
        scope,
        current_raw_value: current.raw_value,
        current_reg_type: current.reg_type,
        current_entries: current.entries,
        items,
    })
}

fn save_undo_snapshot_file(undo_dir: &Path, logger: &AppLogger) -> Result<PathBuf, String> {
    fs::create_dir_all(undo_dir)
        .map_err(|e| format!("Không tạo được thư mục lưu bản hoàn tác PATH: {e}"))?;
    let stamp = Local::now().format("%Y%m%d_%H%M%S_%3f").to_string();
    let undo_path = undo_dir.join(format!("path-undo-{stamp}.json"));
    let current = capture_path_snapshot()?;
    let json = serde_json::to_string_pretty(&current)
        .map_err(|e| format!("Lỗi tạo snapshot hoàn tác PATH: {e}"))?;
    fs::write(&undo_path, json).map_err(|e| format!("Không ghi được file hoàn tác PATH: {e}"))?;
    logger.info(format!(
        "Đã lưu bản hoàn tác PATH tại {}",
        undo_path.display()
    ));
    Ok(undo_path)
}

#[cfg(windows)]
fn write_registry_path_value(
    scope: &PathScope,
    raw_value: &str,
    target_type_name: &str,
) -> Result<String, String> {
    let (root, subkey) = match scope {
        PathScope::User => (RegKey::predef(HKEY_CURRENT_USER), "Environment"),
        PathScope::System => (
            RegKey::predef(HKEY_LOCAL_MACHINE),
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
        ),
    };
    let key = root
        .open_subkey_with_flags(subkey, KEY_READ | KEY_WRITE)
        .map_err(|e| format!("Không mở được Registry PATH để ghi ({scope:?}): {e}"))?;

    let vtype = if target_type_name == "REG_SZ" && !raw_value.contains('%') {
        RegType::REG_SZ
    } else {
        RegType::REG_EXPAND_SZ
    };

    let reg_val = encode_reg_string(raw_value, vtype.clone());
    key.set_raw_value("Path", &reg_val)
        .map_err(|e| format!("Ghi Registry PATH thất bại ({scope:?}): {e}"))?;

    Ok(reg_type_name(&vtype))
}

#[cfg(windows)]
pub fn broadcast_environment_change() -> bool {
    use std::os::windows::ffi::OsStrExt;
    let env_w: Vec<u16> = std::ffi::OsStr::new("Environment")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut result: usize = 0;
    let sent = unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::SendMessageTimeoutW(
            windows_sys::Win32::UI::WindowsAndMessaging::HWND_BROADCAST,
            windows_sys::Win32::UI::WindowsAndMessaging::WM_SETTINGCHANGE,
            0,
            env_w.as_ptr() as isize,
            windows_sys::Win32::UI::WindowsAndMessaging::SMTO_ABORTIFHUNG,
            3000,
            &mut result,
        )
    };
    sent != 0
}

#[cfg(not(windows))]
pub fn broadcast_environment_change() -> bool {
    false
}

pub fn apply_user_path_merge(
    entries_to_add: &[String],
    preferred_reg_type: Option<&str>,
    logger: &AppLogger,
) -> Result<PathWriteResult, String> {
    let undo_dir = default_undo_dir();
    let undo_path = save_undo_snapshot_file(&undo_dir, logger)?;
    let current = read_scope_path(PathScope::User)?;
    let (merged, added_count) = merge_path_entries(&current.entries, entries_to_add);
    let final_raw = merged.join(";");
    let target_type =
        resolve_target_reg_type_name(&current.reg_type, preferred_reg_type, &final_raw);

    #[cfg(windows)]
    let reg_type = write_registry_path_value(&PathScope::User, &final_raw, &target_type)?;
    #[cfg(not(windows))]
    let reg_type = target_type;

    let broadcast = broadcast_environment_change();
    logger.info(format!(
        "Đã cập nhật PATH người dùng (+{added_count} mục, tổng {} mục, kiểu {reg_type}).",
        merged.len()
    ));

    Ok(PathWriteResult {
        scope: PathScope::User,
        added_count,
        final_raw_value: final_raw,
        final_entries: merged,
        reg_type,
        undo_snapshot_path: undo_path.to_string_lossy().to_string(),
        broadcast_sent: broadcast,
        used_elevation: false,
    })
}

pub fn add_user_path_entry_with_undo(
    bin_dir: &str,
    logger: &AppLogger,
) -> Result<PathWriteResult, String> {
    apply_user_path_merge(&[bin_dir.to_string()], None, logger)
}

pub fn apply_system_path_merge_with_elevation(
    entries_to_add: &[String],
    confirmed_system_write: bool,
    preferred_reg_type: Option<&str>,
    logger: &AppLogger,
) -> Result<PathWriteResult, String> {
    if !confirmed_system_write {
        return Err(
            "Ghi PATH hệ thống (HKLM) cần được người dùng xác nhận riêng trước khi thực thi."
                .to_string(),
        );
    }

    let undo_dir = default_undo_dir();
    if is_elevated() {
        return apply_system_path_direct(
            entries_to_add,
            &undo_dir,
            false,
            preferred_reg_type,
            logger,
        );
    }

    logger.info("Ghi PATH hệ thống yêu cầu quyền Quản trị, đang xin phép UAC...");
    let job = ElevatedJob::WriteSystemPath {
        entries: entries_to_add.to_vec(),
        undo_dir: undo_dir.to_string_lossy().to_string(),
        confirmed_system_write: true,
        preferred_reg_type: preferred_reg_type.map(|s| s.to_string()),
    };
    let json = run_elevated_job(&job)?;
    serde_json::from_str(&json).map_err(|e| e.to_string())
}

pub fn apply_system_path_direct(
    entries_to_add: &[String],
    undo_dir: &Path,
    used_elevation: bool,
    preferred_reg_type: Option<&str>,
    logger: &AppLogger,
) -> Result<PathWriteResult, String> {
    let undo_path = save_undo_snapshot_file(undo_dir, logger)?;
    let current = read_scope_path(PathScope::System)?;
    let (merged, added_count) = merge_path_entries(&current.entries, entries_to_add);
    let final_raw = merged.join(";");
    let target_type =
        resolve_target_reg_type_name(&current.reg_type, preferred_reg_type, &final_raw);

    #[cfg(windows)]
    let reg_type = write_registry_path_value(&PathScope::System, &final_raw, &target_type)?;
    #[cfg(not(windows))]
    let reg_type = target_type;

    let broadcast = broadcast_environment_change();
    logger.info(format!(
        "Đã cập nhật PATH hệ thống (+{added_count} mục, tổng {} mục, kiểu {reg_type}).",
        merged.len()
    ));

    Ok(PathWriteResult {
        scope: PathScope::System,
        added_count,
        final_raw_value: final_raw,
        final_entries: merged,
        reg_type,
        undo_snapshot_path: undo_path.to_string_lossy().to_string(),
        broadcast_sent: broadcast,
        used_elevation,
    })
}

pub fn undo_user_path_from_snapshot(
    snapshot_path: &Path,
    logger: &AppLogger,
) -> Result<PathWriteResult, String> {
    let snap = load_path_backup(snapshot_path)?;
    let undo_dir = default_undo_dir();
    let new_undo = save_undo_snapshot_file(&undo_dir, logger)?;
    let target_type = if snap.user_path.raw_value.contains('%') {
        "REG_EXPAND_SZ"
    } else {
        snap.user_path.reg_type.as_str()
    };

    #[cfg(windows)]
    let reg_type =
        write_registry_path_value(&PathScope::User, &snap.user_path.raw_value, target_type)?;
    #[cfg(not(windows))]
    let reg_type = target_type.to_string();

    let broadcast = broadcast_environment_change();
    logger.info("Đã hoàn tác PATH người dùng về bản snapshot trước đó.");
    Ok(PathWriteResult {
        scope: PathScope::User,
        added_count: 0,
        final_raw_value: snap.user_path.raw_value,
        final_entries: snap.user_path.entries,
        reg_type,
        undo_snapshot_path: new_undo.to_string_lossy().to_string(),
        broadcast_sent: broadcast,
        used_elevation: false,
    })
}
