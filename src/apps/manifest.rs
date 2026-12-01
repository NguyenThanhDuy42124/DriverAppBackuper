use super::discovery::{
    classify_winget_eligibility, list_installed_apps, supports_custom_install_dir,
};
use super::safety::{
    compute_sha256, is_symlink_or_reparse_point, make_relative_path, resolve_relative_to_manifest,
    verify_existing_path_inside_root,
};
use crate::logger::AppLogger;
use crate::models::{
    AppEntry, AppLoadBackupResult, AppManifestV2, CompareStatus, InstallerIntegrityCheck,
    IntegrityState,
};
use crate::system::{detect_winget, get_system_info};
use chrono::Local;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize)]
struct LegacyPythonApp {
    #[serde(default)]
    name: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    status: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WingetExportFile {
    #[serde(default)]
    sources: Vec<WingetExportSource>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WingetExportSource {
    #[serde(default)]
    source_details: WingetExportSourceDetails,
    #[serde(default)]
    packages: Vec<WingetExportPackage>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
struct WingetExportSourceDetails {
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WingetExportPackage {
    #[serde(default)]
    package_identifier: String,
}

pub fn save_apps_manifest_v2(
    apps: &[AppEntry],
    file_path: &Path,
    logger: &AppLogger,
) -> Result<String, String> {
    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Không tạo được thư mục lưu danh sách app: {e}"))?;
    }
    let sys = get_system_info(logger);
    let manifest_dir = file_path.parent().unwrap_or_else(|| Path::new("."));

    let normalized_apps: Vec<AppEntry> = apps
        .iter()
        .cloned()
        .map(|mut app| {
            if app.installer_rel_path.is_none() {
                if let Some(abs) = &app.installer_abs_path {
                    let abs_path = Path::new(abs);
                    if abs_path.is_absolute() {
                        let rel = make_relative_path(manifest_dir, abs_path);
                        if !Path::new(&rel).is_absolute() {
                            app.installer_rel_path = Some(rel);
                        }
                    }
                }
            }
            app
        })
        .collect();

    let manifest = AppManifestV2 {
        schema_version: 2,
        created_at: Local::now().to_rfc3339(),
        source_machine: format!("{} ({})", sys.model, sys.username),
        scopes_note: "Phạm vi tách biệt: (1) Danh sách ứng dụng, (2) Bộ cài đặt ngoại tuyến, (3) Dữ liệu app được sao lưu riêng trong tab Dữ liệu app (đã loại trừ Chrome, Edge và phiên đăng nhập).".to_string(),
        apps: normalized_apps,
    };

    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Lỗi tuần tự hóa manifest app: {e}"))?;
    fs::write(file_path, json).map_err(|e| format!("Không ghi được file manifest app: {e}"))?;

    logger.info(format!(
        "Đã lưu manifest ứng dụng v2 ({} mục) tại {}",
        manifest.apps.len(),
        file_path.display()
    ));
    Ok(file_path.to_string_lossy().to_string())
}

pub fn parse_apps_backup_str(
    raw: &str,
    manifest_dir: Option<&Path>,
) -> Result<(String, Vec<AppEntry>), String> {
    let trimmed = raw.trim();
    if trimmed.starts_with('[') {
        let legacy: Vec<LegacyPythonApp> = serde_json::from_str(trimmed)
            .map_err(|e| format!("File JSON danh sách ứng dụng bản Python không hợp lệ: {e}"))?;
        let apps = legacy
            .into_iter()
            .map(|item| {
                let name = if item.name.trim().is_empty() {
                    item.id.clone()
                } else {
                    item.name
                };
                let (catalog_supported, ineligible_reason) =
                    classify_winget_eligibility(&item.id, &item.source);
                AppEntry {
                    name,
                    id: item.id,
                    version: item.version,
                    installed_version: String::new(),
                    available_version: String::new(),
                    source: item.source,
                    manifest_status: if item.status.is_empty() {
                        "Not installed".to_string()
                    } else {
                        item.status
                    },
                    compare_status: CompareStatus::Unverified,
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
                }
            })
            .collect();
        return Ok(("python_legacy_json".to_string(), apps));
    }

    if let Ok(mut v2) = serde_json::from_str::<AppManifestV2>(trimmed) {
        if v2.schema_version >= 2 || !v2.apps.is_empty() {
            if let Some(dir) = manifest_dir {
                for app in &mut v2.apps {
                    if let Some(rel) = &app.installer_rel_path {
                        match resolve_relative_to_manifest(dir, rel) {
                            Ok(resolved) => {
                                app.installer_abs_path =
                                    Some(resolved.to_string_lossy().to_string());
                            }
                            Err(reason) => {
                                app.installer_abs_path = None;
                                app.download_status = Some("BlockedPath".to_string());
                                app.download_reason =
                                    Some(format!("Đường dẫn ngoài thư mục backup: {reason}"));
                            }
                        }
                    } else if let Some(abs) = app.installer_abs_path.clone() {
                        match verify_existing_path_inside_root(Path::new(&abs), dir) {
                            Ok(verified) => {
                                app.installer_abs_path =
                                    Some(verified.to_string_lossy().to_string());
                            }
                            Err(reason) => {
                                app.installer_abs_path = None;
                                app.download_status = Some("BlockedPath".to_string());
                                app.download_reason =
                                    Some(format!("Đường dẫn ngoài thư mục backup: {reason}"));
                            }
                        }
                    }
                }
            }
            for app in &mut v2.apps {
                if app.ineligible_reason.is_none() {
                    let (ok, reason) = classify_winget_eligibility(&app.id, &app.source);
                    app.catalog_supported = ok;
                    app.ineligible_reason = reason;
                }
                if app.installer_type.is_some() {
                    app.supports_custom_install_dir =
                        supports_custom_install_dir(app.installer_type.as_deref());
                }
            }
            return Ok(("fastrestore_v2".to_string(), v2.apps));
        }
    }

    if let Ok(export) = serde_json::from_str::<WingetExportFile>(trimmed) {
        if !export.sources.is_empty() {
            let mut apps = Vec::new();
            for src in export.sources {
                for pkg in src.packages {
                    let (catalog_supported, ineligible_reason) = classify_winget_eligibility(
                        &pkg.package_identifier,
                        &src.source_details.name,
                    );
                    apps.push(AppEntry {
                        name: pkg.package_identifier.clone(),
                        id: pkg.package_identifier,
                        version: String::new(),
                        installed_version: String::new(),
                        available_version: String::new(),
                        source: src.source_details.name.clone(),
                        manifest_status: "Not installed".to_string(),
                        compare_status: CompareStatus::Unverified,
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
                    });
                }
            }
            return Ok(("winget_export_json".to_string(), apps));
        }
    }

    Err("Không nhận diện được định dạng file sao lưu ứng dụng.".to_string())
}

pub fn compare_apps_against_installed(
    backup_apps: Vec<AppEntry>,
    installed_apps: &[AppEntry],
) -> Vec<AppEntry> {
    let by_id: HashMap<String, &AppEntry> = installed_apps
        .iter()
        .filter(|a| !a.id.trim().is_empty())
        .map(|a| (a.id.trim().to_ascii_lowercase(), a))
        .collect();

    let by_name: HashMap<String, &AppEntry> = installed_apps
        .iter()
        .filter(|a| !a.name.trim().is_empty())
        .map(|a| (a.name.trim().to_ascii_lowercase(), a))
        .collect();

    backup_apps
        .into_iter()
        .map(|mut app| {
            let id_key = app.id.trim().to_ascii_lowercase();
            let name_key = app.name.trim().to_ascii_lowercase();
            let matched = by_id.get(&id_key).copied().or_else(|| {
                if !name_key.is_empty() {
                    by_name.get(&name_key).copied()
                } else {
                    None
                }
            });

            if let Some(found) = matched {
                app.installed_version = found.version.clone();
                if app.name == app.id && !found.name.is_empty() {
                    app.name = found.name.clone();
                }
                let backup_ver = app.version.trim();
                let inst_ver = found.version.trim();
                if backup_ver.is_empty()
                    || backup_ver.eq_ignore_ascii_case("unknown")
                    || inst_ver.is_empty()
                    || inst_ver.eq_ignore_ascii_case("unknown")
                {
                    app.compare_status =
                        if inst_ver.eq_ignore_ascii_case("unknown") && !backup_ver.is_empty() {
                            CompareStatus::Unverified
                        } else {
                            CompareStatus::Installed
                        };
                } else if backup_ver.eq_ignore_ascii_case(inst_ver) {
                    app.compare_status = CompareStatus::Installed;
                } else {
                    app.compare_status = CompareStatus::VersionMismatch;
                }
            } else if !app.catalog_supported {
                app.installed_version.clear();
                app.compare_status = CompareStatus::Unverified;
            } else {
                app.installed_version.clear();
                app.compare_status = CompareStatus::NotInstalled;
            }
            app
        })
        .collect()
}

pub fn load_app_backup_and_compare(
    file_path: &Path,
    logger: &AppLogger,
) -> Result<AppLoadBackupResult, String> {
    let raw = fs::read_to_string(file_path)
        .map_err(|e| format!("Không đọc được file sao lưu ứng dụng: {e}"))?;
    let manifest_dir = file_path.parent();
    let (format_detected, apps) = parse_apps_backup_str(&raw, manifest_dir)?;

    let (winget_available, _) = detect_winget();
    let installed = list_installed_apps(logger).unwrap_or_default();
    let notice = if !winget_available {
        Some(
            "Máy đích chưa có WinGet: đã đối chiếu qua Windows Registry. Bộ cài offline, gói Scoop đã tải, driver và PATH vẫn dùng bình thường; app thiếu bộ cài offline cần cài thủ công."
                .to_string(),
        )
    } else {
        None
    };

    let compared = compare_apps_against_installed(apps, &installed);
    Ok(AppLoadBackupResult {
        manifest_path: file_path.to_string_lossy().to_string(),
        format_detected,
        winget_available,
        notice,
        apps: compared,
    })
}

pub fn resolve_app_installer_checked(
    app: &AppEntry,
    manifest_dir: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    if app.download_status.as_deref() == Some("BlockedPath") {
        return Err(app
            .download_reason
            .clone()
            .unwrap_or_else(|| "Đường dẫn bộ cài vượt phạm vi thư mục backup.".to_string()));
    }
    if app.installer_rel_path.is_none() && app.installer_abs_path.is_none() {
        return Ok(None);
    }
    let Some(dir) = manifest_dir else {
        return Err(
            "Thiếu thư mục manifest gốc để kiểm tra giới hạn đường dẫn bộ cài ngoại tuyến."
                .to_string(),
        );
    };

    if let Some(rel) = &app.installer_rel_path {
        let resolved = resolve_relative_to_manifest(dir, rel)?;
        if fs::symlink_metadata(&resolved).is_ok() {
            let verified = verify_existing_path_inside_root(&resolved, dir)?;
            return Ok(Some(verified));
        }
        return Ok(Some(resolved));
    }

    if let Some(abs) = &app.installer_abs_path {
        let verified = verify_existing_path_inside_root(Path::new(abs), dir)?;
        return Ok(Some(verified));
    }

    Ok(None)
}

pub fn resolve_app_installer_path(app: &AppEntry, manifest_dir: Option<&Path>) -> Option<PathBuf> {
    resolve_app_installer_checked(app, manifest_dir)
        .ok()
        .flatten()
}

pub fn verify_offline_installers(
    apps: &[AppEntry],
    manifest_dir: Option<&Path>,
) -> Vec<InstallerIntegrityCheck> {
    apps.iter()
        .filter_map(|app| {
            let resolved = match resolve_app_installer_checked(app, manifest_dir) {
                Ok(Some(p)) => p,
                Ok(None) => return None,
                Err(reason) => {
                    return Some(InstallerIntegrityCheck {
                        app_id: app.id.clone(),
                        app_name: app.name.clone(),
                        file_path: format!("[BỊ CHẶN] {reason}"),
                        exists: false,
                        expected_sha256: app.installer_sha256.clone(),
                        actual_sha256: None,
                        integrity_state: IntegrityState::Mismatch,
                        installer_type: app.installer_type.clone(),
                        supports_custom_install_dir: supports_custom_install_dir(
                            app.installer_type.as_deref(),
                        ),
                    });
                }
            };

            let meta = fs::symlink_metadata(&resolved).ok();
            let exists = meta
                .as_ref()
                .map(|m| m.is_file() && !is_symlink_or_reparse_point(&resolved))
                .unwrap_or(false);
            if !exists {
                return Some(InstallerIntegrityCheck {
                    app_id: app.id.clone(),
                    app_name: app.name.clone(),
                    file_path: resolved.to_string_lossy().to_string(),
                    exists: false,
                    expected_sha256: app.installer_sha256.clone(),
                    actual_sha256: None,
                    integrity_state: IntegrityState::MissingFile,
                    installer_type: app.installer_type.clone(),
                    supports_custom_install_dir: supports_custom_install_dir(
                        app.installer_type.as_deref(),
                    ),
                });
            }

            let actual = compute_sha256(&resolved).ok();
            let state = match (&app.installer_sha256, &actual) {
                (Some(expected), Some(act)) if !expected.trim().is_empty() => {
                    if expected.trim().eq_ignore_ascii_case(act.trim()) {
                        IntegrityState::Verified
                    } else {
                        IntegrityState::Mismatch
                    }
                }
                _ => IntegrityState::NoReferenceHash,
            };

            Some(InstallerIntegrityCheck {
                app_id: app.id.clone(),
                app_name: app.name.clone(),
                file_path: resolved.to_string_lossy().to_string(),
                exists: true,
                expected_sha256: app.installer_sha256.clone(),
                actual_sha256: actual,
                integrity_state: state,
                installer_type: app.installer_type.clone(),
                supports_custom_install_dir: supports_custom_install_dir(
                    app.installer_type.as_deref(),
                ),
            })
        })
        .collect()
}
