use crate::logger::AppLogger;
use crate::models::{AppEntry, CompareStatus};
use crate::system::{command_hidden, detect_winget};
use std::collections::HashSet;

pub fn supports_custom_install_dir(installer_type: Option<&str>) -> bool {
    let Some(kind) = installer_type else {
        return false;
    };
    matches!(
        kind.trim().to_ascii_lowercase().as_str(),
        "inno" | "nullsoft" | "wix" | "msi" | "burn" | "exe" | "portable" | "zip" | "7z" | "7z_sfx"
    )
}

pub fn classify_winget_eligibility(id: &str, source: &str) -> (bool, Option<String>) {
    if source.eq_ignore_ascii_case("scoop") {
        return (true, None);
    }
    let trimmed = id.trim();
    if trimmed.is_empty() {
        return (false, Some("Thiếu App ID — cần cài thủ công.".to_string()));
    }
    let upper = trimmed.to_ascii_uppercase();
    if upper.starts_with("ARP\\") || upper.starts_with("MSIX\\") {
        return (
            false,
            Some("Ứng dụng cục bộ (ARP/MSIX) không có ID danh mục — cần cài thủ công.".to_string()),
        );
    }
    if source.trim().is_empty() && !trimmed.contains('.') {
        return (
            false,
            Some(
                "Không có WinGet/Scoop ID phù hợp — tìm trong danh mục Scoop hoặc cài thủ công."
                    .to_string(),
            ),
        );
    }
    (true, None)
}

pub fn parse_winget_list_output(output: &str) -> Vec<AppEntry> {
    let cleaned_lines: Vec<String> = output
        .lines()
        .map(|raw| {
            raw.rsplit('\r')
                .next()
                .unwrap_or(raw)
                .trim_end()
                .to_string()
        })
        .filter(|l| !l.trim().is_empty())
        .collect();

    let mut sep_idx = None;
    for (idx, line) in cleaned_lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.len() >= 15 && trimmed.chars().all(|c| c == '-') {
            sep_idx = Some(idx);
            break;
        }
    }

    let Some(dash_idx) = sep_idx else {
        return Vec::new();
    };
    if dash_idx == 0 {
        return Vec::new();
    }

    let header = &cleaned_lines[dash_idx - 1];
    let col_positions = detect_header_offsets(header);
    let mut apps = Vec::new();

    for line in &cleaned_lines[dash_idx + 1..] {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.chars().all(|c| c == '-') {
            continue;
        }
        if let Some(parsed) = parse_winget_row(line, &col_positions) {
            apps.push(parsed);
        }
    }
    apps
}

#[derive(Debug, Default)]
struct ColumnOffsets {
    id: Option<usize>,
    version: Option<usize>,
    available: Option<usize>,
    source: Option<usize>,
}

fn detect_header_offsets(header: &str) -> ColumnOffsets {
    let chars: Vec<char> = header.chars().collect();
    let find_word = |words: &[&str]| -> Option<usize> {
        for word in words {
            let target: Vec<char> = word.chars().collect();
            if target.is_empty() || target.len() > chars.len() {
                continue;
            }
            for idx in 0..=chars.len() - target.len() {
                let left_ok = idx == 0 || chars[idx - 1].is_whitespace();
                let right_ok =
                    idx + target.len() == chars.len() || chars[idx + target.len()].is_whitespace();
                if left_ok && right_ok && chars[idx..idx + target.len()] == target[..] {
                    return Some(idx);
                }
            }
        }
        None
    };

    ColumnOffsets {
        id: find_word(&["Id", "ID", "Mã"]),
        version: find_word(&["Version", "Phiên bản"]),
        available: find_word(&["Available", "Khả dụng"]),
        source: find_word(&["Source", "Nguồn"]),
    }
}

fn slice_chars(chars: &[char], start: usize, end: usize) -> String {
    if start >= chars.len() {
        return String::new();
    }
    let clamped_end = end.min(chars.len());
    if clamped_end <= start {
        return String::new();
    }
    chars[start..clamped_end]
        .iter()
        .collect::<String>()
        .trim()
        .to_string()
}

fn parse_winget_row(line: &str, cols: &ColumnOffsets) -> Option<AppEntry> {
    let chars: Vec<char> = line.chars().collect();
    let (Some(id_col), Some(ver_col)) = (cols.id, cols.version) else {
        return parse_winget_row_fallback(line);
    };

    let boundary_clean = id_col == 0
        || id_col >= chars.len()
        || chars[id_col - 1].is_whitespace()
        || chars[id_col].is_whitespace();
    if !boundary_clean {
        return parse_winget_row_fallback(line);
    }

    let name = slice_chars(&chars, 0, id_col);
    let app_id = slice_chars(&chars, id_col, ver_col);
    let ver_end = cols.available.or(cols.source).unwrap_or(chars.len());
    let version = slice_chars(&chars, ver_col, ver_end);
    let available = match (cols.available, cols.source) {
        (Some(av), Some(src)) => slice_chars(&chars, av, src),
        (Some(av), None) => slice_chars(&chars, av, chars.len()),
        _ => String::new(),
    };
    let source = match cols.source {
        Some(src) => slice_chars(&chars, src, chars.len()),
        None => String::new(),
    };

    if name.is_empty() && app_id.is_empty() {
        return None;
    }

    let (catalog_supported, ineligible_reason) = classify_winget_eligibility(&app_id, &source);
    Some(AppEntry {
        name,
        id: app_id,
        version: version.clone(),
        installed_version: version,
        available_version: available,
        source,
        manifest_status: "Installed".to_string(),
        compare_status: CompareStatus::Installed,
        catalog_supported,
        ineligible_reason,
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
    })
}

fn parse_winget_row_fallback(line: &str) -> Option<AppEntry> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut space_run = 0usize;

    for ch in line.trim().chars() {
        if ch == ' ' {
            space_run += 1;
            if space_run == 1 {
                current.push(ch);
            } else if space_run == 2 {
                current.pop();
                let trimmed = current.trim().to_string();
                if !trimmed.is_empty() {
                    parts.push(trimmed);
                }
                current.clear();
            }
        } else {
            space_run = 0;
            current.push(ch);
        }
    }
    let tail = current.trim().to_string();
    if !tail.is_empty() {
        parts.push(tail);
    }
    if parts.len() < 2 {
        return None;
    }

    let name = parts[0].clone();
    let app_id = parts[1].clone();
    let version = parts.get(2).cloned().unwrap_or_default();
    let (available, source) = if parts.len() >= 5 {
        (parts[3].clone(), parts[4].clone())
    } else if parts.len() == 4 {
        let last = parts[3].clone();
        if last.eq_ignore_ascii_case("winget") || last.eq_ignore_ascii_case("msstore") {
            (String::new(), last)
        } else {
            (last, String::new())
        }
    } else {
        (String::new(), String::new())
    };

    let (catalog_supported, ineligible_reason) = classify_winget_eligibility(&app_id, &source);
    Some(AppEntry {
        name,
        id: app_id,
        version: version.clone(),
        installed_version: version,
        available_version: available,
        source,
        manifest_status: "Installed".to_string(),
        compare_status: CompareStatus::Installed,
        catalog_supported,
        ineligible_reason,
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
    })
}

pub fn list_registry_installed_apps() -> Vec<AppEntry> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
        use winreg::RegKey;

        let locations = [
            (
                RegKey::predef(HKEY_LOCAL_MACHINE),
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
            (
                RegKey::predef(HKEY_LOCAL_MACHINE),
                r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
            (
                RegKey::predef(HKEY_CURRENT_USER),
                r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
            ),
        ];

        for (root, subkey) in locations {
            let Ok(parent) = root.open_subkey_with_flags(subkey, KEY_READ) else {
                continue;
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
                let dedup = trimmed.to_ascii_lowercase();
                if !seen.insert(dedup) {
                    continue;
                }
                out.push(AppEntry {
                    name: trimmed,
                    id: key_name,
                    version: version.trim().to_string(),
                    installed_version: version.trim().to_string(),
                    available_version: String::new(),
                    source: "registry".to_string(),
                    manifest_status: "Installed".to_string(),
                    compare_status: CompareStatus::Installed,
                    catalog_supported: false,
                    ineligible_reason: Some(
                        "Phát hiện từ Windows Registry — không cần WinGet.".to_string(),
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
    }

    out
}

pub fn list_installed_apps(logger: &AppLogger) -> Result<Vec<AppEntry>, String> {
    let (winget_ok, _) = detect_winget();
    let reg_apps = list_registry_installed_apps();

    if !winget_ok {
        logger.warn("Không có WinGet; đang liệt kê ứng dụng từ Windows Registry Uninstall.");
        return Ok(reg_apps);
    }

    let out = command_hidden("winget")
        .args([
            "list",
            "--accept-source-agreements",
            "--disable-interactivity",
        ])
        .output();

    match out {
        Ok(res) if res.status.success() || !res.stdout.is_empty() => {
            let stdout = String::from_utf8_lossy(&res.stdout);
            let mut apps = parse_winget_list_output(&stdout);
            let mut known_names: HashSet<String> = apps
                .iter()
                .map(|a| a.name.trim().to_ascii_lowercase())
                .collect();
            for ra in reg_apps {
                if known_names.insert(ra.name.trim().to_ascii_lowercase()) {
                    apps.push(ra);
                }
            }
            logger.info(format!(
                "Đã tải {} ứng dụng (WinGet + Registry).",
                apps.len()
            ));
            Ok(apps)
        }
        _ => {
            logger.warn("winget list không trả về dữ liệu; dùng danh sách Registry Uninstall.");
            Ok(reg_apps)
        }
    }
}
