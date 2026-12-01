use super::discovery::supports_custom_install_dir;
use super::manifest::{parse_apps_backup_str, save_apps_manifest_v2};
use super::safety::{compute_sha256, make_relative_path};
use crate::http_client::{http_download_to_file, http_get_text};
use crate::logger::AppLogger;
use crate::models::{AppDownloadItemResult, AppEntry, CompareStatus, ScoopSearchEntry};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub fn curated_tested_scoop_names() -> &'static [(&'static str, &'static str)] {
    &[
        ("Main", "ripgrep"),
        ("Main", "fd"),
        ("Main", "fzf"),
        ("Main", "jq"),
        ("Main", "fastfetch"),
        ("Main", "gh"),
    ]
}

fn is_curated_tested_scoop(bucket: &str, name: &str) -> bool {
    curated_tested_scoop_names()
        .iter()
        .any(|(b, n)| b.eq_ignore_ascii_case(bucket) && n.eq_ignore_ascii_case(name))
}

fn value_has_non_empty(v: Option<&serde_json::Value>) -> bool {
    match v {
        None | Some(serde_json::Value::Null) => false,
        Some(serde_json::Value::String(s)) => !s.trim().is_empty(),
        Some(serde_json::Value::Array(arr)) => !arr.is_empty(),
        Some(serde_json::Value::Object(map)) => !map.is_empty(),
        Some(serde_json::Value::Bool(b)) => *b,
        Some(_) => true,
    }
}

fn extract_scoop_depends(val: &serde_json::Value) -> Vec<String> {
    match val.get("depends") {
        Some(serde_json::Value::String(s)) if !s.trim().is_empty() => {
            vec![s.trim().to_string()]
        }
        Some(serde_json::Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| v.as_str().map(str::trim))
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

pub fn parse_scoop_manifest_json(
    name: &str,
    bucket: &str,
    raw_json: &str,
) -> Result<ScoopSearchEntry, String> {
    let val: serde_json::Value = serde_json::from_str(raw_json)
        .map_err(|e| format!("Manifest Scoop '{name}' không hợp lệ: {e}"))?;

    let version = val
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let description = val
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let homepage = val
        .get("homepage")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let license = match val.get("license") {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Object(obj)) => obj
            .get("identifier")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        _ => String::new(),
    };

    let arch_obj = val.get("architecture");
    let (architecture, selected_arch) = if let Some(a64) = arch_obj.and_then(|a| a.get("64bit")) {
        ("64bit".to_string(), Some(a64))
    } else if let Some(a32) = arch_obj.and_then(|a| a.get("32bit")) {
        ("32bit".to_string(), Some(a32))
    } else if arch_obj.and_then(|a| a.get("arm64")).is_some() && val.get("url").is_none() {
        ("arm64".to_string(), arch_obj.and_then(|a| a.get("arm64")))
    } else {
        ("any".to_string(), None)
    };

    let url = extract_first_str(
        selected_arch
            .and_then(|a| a.get("url"))
            .or_else(|| val.get("url")),
    );
    let hash_raw = extract_first_str(
        selected_arch
            .and_then(|a| a.get("hash"))
            .or_else(|| val.get("hash")),
    );
    let hash = hash_raw.map(|h| {
        h.strip_prefix("sha256:")
            .unwrap_or(&h)
            .trim()
            .to_ascii_lowercase()
    });
    let extract_dir = extract_first_str(
        selected_arch
            .and_then(|a| a.get("extract_dir"))
            .or_else(|| val.get("extract_dir")),
    );

    let bin_commands = extract_scoop_bin_commands(
        selected_arch
            .and_then(|a| a.get("bin"))
            .or_else(|| val.get("bin")),
    );

    let installer_type = infer_scoop_installer_type(url.as_deref(), &val);
    let supports_custom_dir = supports_custom_install_dir(Some(&installer_type));
    let depends = extract_scoop_depends(&val);
    let script_keys = [
        "pre_install",
        "post_install",
        "installer",
        "uninstaller",
        "pre_uninstall",
        "post_uninstall",
    ];
    let has_scripts = script_keys.iter().any(|k| {
        value_has_non_empty(val.get(*k))
            || value_has_non_empty(selected_arch.and_then(|a| a.get(*k)))
    });

    let curated_ok = is_curated_tested_scoop(bucket, name)
        && matches!(
            installer_type.as_str(),
            "zip" | "7z" | "portable" | "inno" | "msi" | "nullsoft"
        );
    let (tested_supported, manual_only, support_reason) = if url.is_none() {
        (
            false,
            true,
            "Cài thủ công: manifest không có URL tải cho Windows x64.".to_string(),
        )
    } else if architecture == "arm64" {
        (
            false,
            true,
            "Cài thủ công: manifest chỉ khai báo kiến trúc ARM64.".to_string(),
        )
    } else if !depends.is_empty() {
        (
            false,
            true,
            format!(
                "Cài thủ công: gói có dependency riêng ({}).",
                depends.join(", ")
            ),
        )
    } else if has_scripts {
        (
            false,
            true,
            "Cài thủ công: gói có script pre_install/post_install/installer cần Scoop runtime."
                .to_string(),
        )
    } else if !curated_ok {
        (
            false,
            true,
            "Cài thủ công: gói ngoài danh sách Scoop đã kiểm thử — dùng URL/SHA256 để cài trực tiếp khi cần."
                .to_string(),
        )
    } else {
        (
            true,
            false,
            "Đã kiểm thử: tải trực tiếp từ manifest, kiểm tra SHA256 và giải nén không cần Scoop runtime."
                .to_string(),
        )
    };

    Ok(ScoopSearchEntry {
        name: name.to_string(),
        bucket: bucket.to_string(),
        version,
        description,
        homepage,
        license,
        architecture,
        url,
        hash,
        installer_type,
        supports_custom_install_dir: supports_custom_dir,
        bin_commands,
        extract_dir,
        has_scripts,
        depends,
        tested_supported,
        manual_only,
        support_reason,
    })
}

fn extract_first_str(v: Option<&serde_json::Value>) -> Option<String> {
    match v {
        Some(serde_json::Value::String(s)) => Some(s.clone()),
        Some(serde_json::Value::Array(arr)) => arr
            .first()
            .and_then(|item| item.as_str())
            .map(|s| s.to_string()),
        _ => None,
    }
}

fn extract_scoop_bin_commands(v: Option<&serde_json::Value>) -> Vec<String> {
    let mut cmds = Vec::new();
    let push_path = |p: &str, out: &mut Vec<String>| {
        if let Some(stem) = Path::new(p).file_stem().and_then(|s| s.to_str()) {
            if !stem.is_empty() {
                out.push(stem.to_string());
            }
        }
    };
    match v {
        Some(serde_json::Value::String(s)) => push_path(s, &mut cmds),
        Some(serde_json::Value::Array(arr)) => {
            for item in arr {
                match item {
                    serde_json::Value::String(s) => push_path(s, &mut cmds),
                    serde_json::Value::Array(sub) => {
                        if let Some(alias) = sub.get(1).and_then(|x| x.as_str()) {
                            if !alias.is_empty() {
                                cmds.push(alias.to_string());
                                continue;
                            }
                        }
                        if let Some(bin_p) = sub.first().and_then(|x| x.as_str()) {
                            push_path(bin_p, &mut cmds);
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    cmds
}

fn infer_scoop_installer_type(url: Option<&str>, manifest: &serde_json::Value) -> String {
    if manifest.get("innosetup").and_then(|v| v.as_bool()) == Some(true) {
        return "inno".to_string();
    }
    let clean_url = url
        .unwrap_or("")
        .split('#')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if clean_url.ends_with(".7z.exe") {
        "7z_sfx".to_string()
    } else if clean_url.ends_with(".zip") {
        "zip".to_string()
    } else if clean_url.ends_with(".7z") {
        "7z".to_string()
    } else if clean_url.ends_with(".msi") {
        "msi".to_string()
    } else if clean_url.ends_with(".exe") {
        "portable".to_string()
    } else {
        "zip".to_string()
    }
}

pub fn scoop_cache_index_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("TEMP").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("FastRestore").join("scoop-catalog-index.json")
}

pub fn load_curated_tested_scoop_catalog(
    logger: &AppLogger,
) -> Result<Vec<ScoopSearchEntry>, String> {
    let mut results = Vec::new();
    for (bucket, name) in curated_tested_scoop_names() {
        let url = format!(
            "https://raw.githubusercontent.com/ScoopInstaller/{bucket}/master/bucket/{name}.json"
        );
        if let Ok(raw) = http_get_text(&url) {
            if let Ok(entry) = parse_scoop_manifest_json(name, bucket, &raw) {
                results.push(entry);
            }
        }
    }
    logger.info(format!(
        "Đã nạp {} gói Scoop thuộc danh mục đã kiểm thử.",
        results.len()
    ));
    Ok(results)
}

pub fn search_scoop_catalog(
    query: &str,
    logger: &AppLogger,
) -> Result<Vec<ScoopSearchEntry>, String> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return load_curated_tested_scoop_catalog(logger);
    }

    let mut matched_names: Vec<(String, String)> = Vec::new();
    for (bucket, name) in curated_tested_scoop_names() {
        if name.to_ascii_lowercase().contains(&q) {
            matched_names.push(((*bucket).to_string(), (*name).to_string()));
        }
    }

    let index_items = load_or_fetch_scoop_index(logger).unwrap_or_default();
    for (bucket, name) in index_items {
        if name.to_ascii_lowercase().contains(&q)
            && !matched_names
                .iter()
                .any(|(b, n)| b.eq_ignore_ascii_case(&bucket) && n.eq_ignore_ascii_case(&name))
        {
            matched_names.push((bucket, name));
            if matched_names.len() >= 15 {
                break;
            }
        }
    }

    // Prioritize exact match if not already included or if GitHub index rate-limited
    if !matched_names
        .iter()
        .any(|(_, n)| n.eq_ignore_ascii_case(&q))
    {
        matched_names.insert(0, ("Main".to_string(), q.clone()));
        matched_names.insert(1, ("Extras".to_string(), q.clone()));
    }

    let mut results = Vec::new();
    let mut seen = HashSet::new();
    for (bucket, name) in matched_names.into_iter().take(12) {
        let key = format!(
            "{}/{}",
            bucket.to_ascii_lowercase(),
            name.to_ascii_lowercase()
        );
        if !seen.insert(key) {
            continue;
        }
        let url = format!(
            "https://raw.githubusercontent.com/ScoopInstaller/{bucket}/master/bucket/{name}.json"
        );
        if let Ok(raw) = http_get_text(&url) {
            if let Ok(entry) = parse_scoop_manifest_json(&name, &bucket, &raw) {
                results.push(entry);
            }
        }
    }

    results.sort_by(|a, b| {
        b.tested_supported.cmp(&a.tested_supported).then_with(|| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
        })
    });

    logger.info(format!(
        "Tìm kiếm danh mục Scoop '{query}': {} kết quả ({} gói đã kiểm thử).",
        results.len(),
        results.iter().filter(|r| r.tested_supported).count()
    ));
    Ok(results)
}

fn load_or_fetch_scoop_index(logger: &AppLogger) -> Result<Vec<(String, String)>, String> {
    let cache_path = scoop_cache_index_path();
    if let Ok(meta) = fs::metadata(&cache_path) {
        if let Ok(modified) = meta.modified() {
            if modified
                .elapsed()
                .map(|d| d.as_secs() < 86400)
                .unwrap_or(false)
            {
                if let Ok(raw) = fs::read_to_string(&cache_path) {
                    if let Ok(cached) = serde_json::from_str::<Vec<(String, String)>>(&raw) {
                        return Ok(cached);
                    }
                }
            }
        }
    }

    let mut items = Vec::new();
    for bucket in ["Main", "Extras"] {
        let api_url = format!(
            "https://api.github.com/repos/ScoopInstaller/{bucket}/git/trees/master?recursive=1"
        );
        if let Ok(raw) = http_get_text(&api_url) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(tree) = json.get("tree").and_then(|t| t.as_array()) {
                    for node in tree {
                        if let Some(path) = node.get("path").and_then(|p| p.as_str()) {
                            if let Some(rest) = path.strip_prefix("bucket/") {
                                if let Some(name) = rest.strip_suffix(".json") {
                                    items.push((bucket.to_string(), name.to_string()));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if !items.is_empty() {
        if let Some(parent) = cache_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(
            &cache_path,
            serde_json::to_string(&items).unwrap_or_default(),
        );
        logger.info(format!("Đã cập nhật chỉ mục Scoop ({} gói).", items.len()));
    }
    Ok(items)
}

pub fn download_scoop_package(
    pkg: &ScoopSearchEntry,
    save_dir: &Path,
    manifest_path: Option<&Path>,
    logger: &AppLogger,
) -> Result<AppDownloadItemResult, String> {
    if pkg.manual_only || !pkg.tested_supported {
        return Err(format!(
            "Gói Scoop '{}' hiện ở chế độ Cài thủ công ({}). URL chính thức: {}",
            pkg.name,
            pkg.support_reason,
            pkg.url.as_deref().unwrap_or(&pkg.homepage)
        ));
    }
    let raw_url = pkg.url.as_deref().ok_or_else(|| {
        format!(
            "Gói Scoop '{}' không có URL tải xuống cho kiến trúc 64-bit.",
            pkg.name
        )
    })?;
    let clean_url = raw_url.split('#').next().unwrap_or(raw_url).trim();
    let file_name = clean_url
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("package.zip");

    let pkg_dir = save_dir.join(format!("scoop_{}", pkg.name));
    fs::create_dir_all(&pkg_dir)
        .map_err(|e| format!("Không tạo được thư mục tải gói Scoop: {e}"))?;
    let dest_file = pkg_dir.join(file_name);

    logger.progress(
        "app_download",
        30,
        format!("Đang tải gói Scoop {} từ {}...", pkg.name, clean_url),
    );
    http_download_to_file(clean_url, &dest_file)?;

    let actual_sha = compute_sha256(&dest_file)?;
    if let Some(expected) = &pkg.hash {
        if !expected.is_empty() && !expected.eq_ignore_ascii_case(&actual_sha) {
            let _ = fs::remove_file(&dest_file);
            return Err(format!(
                "SHA256 gói Scoop '{}' không khớp ({actual_sha} != {expected}); đã hủy lưu.",
                pkg.name
            ));
        }
    }

    let effective_manifest = manifest_path
        .map(PathBuf::from)
        .unwrap_or_else(|| save_dir.join("apps-manifest.json"));
    let manifest_dir = effective_manifest.parent().unwrap_or(save_dir);
    let rel = make_relative_path(manifest_dir, &dest_file);
    let abs = dest_file.to_string_lossy().to_string();

    let mut existing_apps = if effective_manifest.is_file() {
        fs::read_to_string(&effective_manifest)
            .ok()
            .and_then(|s| parse_apps_backup_str(&s, Some(manifest_dir)).ok())
            .map(|(_, list)| list)
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let entry = AppEntry {
        name: pkg.name.clone(),
        id: format!("scoop/{}/{}", pkg.bucket, pkg.name),
        version: pkg.version.clone(),
        installed_version: String::new(),
        available_version: String::new(),
        source: "scoop".to_string(),
        manifest_status: "Not installed".to_string(),
        compare_status: CompareStatus::NotInstalled,
        catalog_supported: true,
        ineligible_reason: None,
        installer_type: Some(pkg.installer_type.clone()),
        supports_custom_install_dir: pkg.supports_custom_install_dir,
        installer_rel_path: Some(rel.clone()),
        installer_abs_path: Some(abs.clone()),
        installer_sha256: Some(actual_sha.clone()),
        installer_url: Some(clean_url.to_string()),
        download_status: Some("Downloaded".to_string()),
        download_reason: Some("Đã tải từ danh mục Scoop và xác minh SHA256.".to_string()),
        cli_commands: pkg.bin_commands.clone(),
        extract_dir: pkg.extract_dir.clone(),
    };

    if let Some(pos) = existing_apps.iter().position(|a| a.id == entry.id) {
        existing_apps[pos] = entry;
    } else {
        existing_apps.push(entry);
    }
    save_apps_manifest_v2(&existing_apps, &effective_manifest, logger)?;

    logger.progress(
        "app_download",
        100,
        format!("Đã tải xong gói Scoop {} tại {}", pkg.name, abs),
    );
    Ok(AppDownloadItemResult {
        app_id: format!("scoop/{}/{}", pkg.bucket, pkg.name),
        app_name: pkg.name.clone(),
        success: true,
        relative_path: Some(rel),
        absolute_path: Some(abs),
        sha256: Some(actual_sha),
        installer_type: Some(pkg.installer_type.clone()),
        supports_custom_install_dir: pkg.supports_custom_install_dir,
        reason: "Đã tải từ danh mục Scoop và xác minh SHA256".to_string(),
    })
}
