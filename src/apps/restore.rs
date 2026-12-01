use super::cli_verify::verify_cli_commands_for_app;
use super::discovery::{list_installed_apps, supports_custom_install_dir};
use super::manifest::{
    compare_apps_against_installed, resolve_app_installer_checked, resolve_app_installer_path,
    verify_offline_installers,
};
use super::safety::verify_existing_path_inside_root;
use crate::logger::AppLogger;
use crate::models::{
    AppEntry, AppInstallItemResult, AppInstallRequestItem, AppRestoreSummary, CompareStatus,
    IntegrityState,
};
use crate::system::{command_hidden, detect_winget};
use std::fs;
use std::path::{Path, PathBuf};

pub fn restore_apps(
    requests: Vec<AppInstallRequestItem>,
    prefer_offline: bool,
    confirmed_offline_execution: bool,
    manifest_path: Option<&Path>,
    logger: &AppLogger,
) -> Result<AppRestoreSummary, String> {
    let manifest_dir = manifest_path.and_then(|p| p.parent());
    let (winget_available, _) = detect_winget();

    let will_run_offline = requests.iter().any(|r| {
        prefer_offline
            && resolve_app_installer_path(&r.app, manifest_dir)
                .map(|p| p.exists())
                .unwrap_or(false)
    });
    if will_run_offline && !confirmed_offline_execution {
        return Err(
            "Cần xác nhận của người dùng trước khi kiểm tra SHA256 và chạy bộ cài ngoại tuyến đã lưu."
                .to_string(),
        );
    }

    let mut items = Vec::new();
    let mut installed_count = 0;
    let mut failed_count = 0;
    let mut skipped_count = 0;
    let total = requests.len();

    for (idx, req) in requests.iter().enumerate() {
        let app = &req.app;
        let percent = (((idx + 1) * 90) / total.max(1)) as u8;
        let custom_dir = req.install_dir.as_deref().map(str::trim).filter(|s| {
            !s.is_empty() && supports_custom_install_dir(app.installer_type.as_deref())
        });

        let local_installer_check = if prefer_offline {
            Some(resolve_app_installer_checked(app, manifest_dir))
        } else {
            None
        };

        if let Some(Err(block_err)) = &local_installer_check {
            failed_count += 1;
            let msg = format!("Từ chối đường dẫn bộ cài không hợp lệ: {block_err}");
            logger.error(&msg);
            items.push(AppInstallItemResult {
                app_id: app.id.clone(),
                app_name: app.name.clone(),
                method: "OfflineInstaller".to_string(),
                success: false,
                exit_code: -1,
                message: msg,
                post_status: app.compare_status.clone(),
                cli_checks: Vec::new(),
            });
            continue;
        }

        let local_installer = match local_installer_check {
            Some(Ok(Some(p))) if fs::symlink_metadata(&p).is_ok() => Some(p),
            _ => None,
        };

        if let Some(local_path) = local_installer {
            if let Some(dir) = manifest_dir {
                if let Err(err) = verify_existing_path_inside_root(&local_path, dir) {
                    failed_count += 1;
                    let msg = format!("Từ chối chạy bộ cài vì đường dẫn không an toàn: {err}");
                    logger.error(&msg);
                    items.push(AppInstallItemResult {
                        app_id: app.id.clone(),
                        app_name: app.name.clone(),
                        method: "OfflineInstaller".to_string(),
                        success: false,
                        exit_code: -1,
                        message: msg,
                        post_status: app.compare_status.clone(),
                        cli_checks: Vec::new(),
                    });
                    continue;
                }
            }
            let checks = verify_offline_installers(std::slice::from_ref(app), manifest_dir);
            if let Some(chk) = checks.first() {
                if chk.integrity_state == IntegrityState::Mismatch {
                    failed_count += 1;
                    let msg = format!(
                        "Từ chối chạy bộ cài vì SHA256 không khớp ({} != {}).",
                        chk.actual_sha256.as_deref().unwrap_or("?"),
                        chk.expected_sha256.as_deref().unwrap_or("?")
                    );
                    logger.error(&msg);
                    items.push(AppInstallItemResult {
                        app_id: app.id.clone(),
                        app_name: app.name.clone(),
                        method: "OfflineInstaller".to_string(),
                        success: false,
                        exit_code: -1,
                        message: msg,
                        post_status: app.compare_status.clone(),
                        cli_checks: Vec::new(),
                    });
                    continue;
                }
            }

            logger.progress(
                "app_restore",
                percent,
                format!("Đang cài từ gói offline: {}", local_path.display()),
            );
            let default_portable_dir = default_portable_dir(&app.name);
            let effective_portable_dir = custom_dir
                .map(PathBuf::from)
                .unwrap_or_else(|| default_portable_dir.clone());

            let (ok, code, msg) = execute_local_installer(
                &local_path,
                app.installer_type.as_deref(),
                custom_dir,
                &effective_portable_dir,
            );
            if ok {
                installed_count += 1;
            } else {
                failed_count += 1;
            }
            items.push(AppInstallItemResult {
                app_id: app.id.clone(),
                app_name: app.name.clone(),
                method: "OfflineInstaller".to_string(),
                success: ok,
                exit_code: code,
                message: msg,
                post_status: if ok {
                    CompareStatus::Installed
                } else {
                    app.compare_status.clone()
                },
                cli_checks: Vec::new(),
            });
            continue;
        }

        if app.source.eq_ignore_ascii_case("scoop") {
            failed_count += 1;
            items.push(AppInstallItemResult {
                app_id: app.id.clone(),
                app_name: app.name.clone(),
                method: "Scoop".to_string(),
                success: false,
                exit_code: -1,
                message: "Chưa có file gói Scoop cục bộ — hãy tải gói từ danh mục Scoop trước."
                    .to_string(),
                post_status: CompareStatus::NotInstalled,
                cli_checks: Vec::new(),
            });
            continue;
        }

        if !app.catalog_supported {
            skipped_count += 1;
            let msg = app
                .ineligible_reason
                .clone()
                .unwrap_or_else(|| "Thiếu ID phù hợp — cần cài thủ công.".to_string());
            items.push(AppInstallItemResult {
                app_id: app.id.clone(),
                app_name: app.name.clone(),
                method: "Manual".to_string(),
                success: false,
                exit_code: -1,
                message: msg,
                post_status: CompareStatus::Unverified,
                cli_checks: Vec::new(),
            });
            continue;
        }

        if !winget_available {
            failed_count += 1;
            items.push(AppInstallItemResult {
                app_id: app.id.clone(),
                app_name: app.name.clone(),
                method: "Winget".to_string(),
                success: false,
                exit_code: -1,
                message: "Thiếu WinGet và chưa có bộ cài ngoại tuyến trong gói backup.".to_string(),
                post_status: CompareStatus::Unverified,
                cli_checks: Vec::new(),
            });
            continue;
        }

        let mut args = vec![
            "install".to_string(),
            "--id".to_string(),
            app.id.clone(),
            "-e".to_string(),
            "--silent".to_string(),
            "--accept-package-agreements".to_string(),
            "--accept-source-agreements".to_string(),
            "--disable-interactivity".to_string(),
        ];
        if let Some(dir) = custom_dir {
            args.push("-l".to_string());
            args.push(dir.to_string());
        }

        let out = command_hidden("winget").args(&args).output();
        match out {
            Ok(res) => {
                let code = res.status.code().unwrap_or(-1);
                let msg = format!(
                    "{} {}",
                    String::from_utf8_lossy(&res.stdout).trim(),
                    String::from_utf8_lossy(&res.stderr).trim()
                )
                .trim()
                .to_string();
                if res.status.success() {
                    installed_count += 1;
                } else {
                    failed_count += 1;
                }
                items.push(AppInstallItemResult {
                    app_id: app.id.clone(),
                    app_name: app.name.clone(),
                    method: "Winget".to_string(),
                    success: res.status.success(),
                    exit_code: code,
                    message: msg,
                    post_status: app.compare_status.clone(),
                    cli_checks: Vec::new(),
                });
            }
            Err(e) => {
                failed_count += 1;
                items.push(AppInstallItemResult {
                    app_id: app.id.clone(),
                    app_name: app.name.clone(),
                    method: "Winget".to_string(),
                    success: false,
                    exit_code: -1,
                    message: format!("Không chạy được winget install: {e}"),
                    post_status: app.compare_status.clone(),
                    cli_checks: Vec::new(),
                });
            }
        }
    }

    let installed_now = list_installed_apps(logger).unwrap_or_default();
    let raw_apps: Vec<AppEntry> = requests.iter().map(|r| r.app.clone()).collect();
    let rescanned_apps = compare_apps_against_installed(raw_apps, &installed_now);

    let mut all_cli_checks = Vec::new();
    for (idx, item) in items.iter_mut().enumerate() {
        if item.method != "OfflineInstaller" || !item.success {
            if let Some(updated) = rescanned_apps.get(idx) {
                item.post_status = updated.compare_status.clone();
            }
        }
        let custom_dir = requests[idx]
            .install_dir
            .as_deref()
            .map(PathBuf::from)
            .or_else(|| {
                if requests[idx].app.source.eq_ignore_ascii_case("scoop") {
                    Some(default_portable_dir(&requests[idx].app.name))
                } else {
                    None
                }
            });
        let checks = verify_cli_commands_for_app(&requests[idx].app, custom_dir.as_deref());
        item.cli_checks = checks.clone();
        all_cli_checks.extend(checks);
    }

    logger.progress(
        "app_restore",
        100,
        format!("Cài đặt ứng dụng xong: thành công {installed_count}, lỗi {failed_count}, bỏ qua {skipped_count}"),
    );

    Ok(AppRestoreSummary {
        installed_count,
        failed_count,
        skipped_count,
        items,
        rescanned_apps,
        cli_checks: all_cli_checks,
    })
}

fn default_portable_dir(app_name: &str) -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Tools"));
    let safe: String = app_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    base.join("Programs").join("FastRestore").join(safe)
}

fn execute_local_installer(
    path: &Path,
    installer_type: Option<&str>,
    custom_dir: Option<&str>,
    portable_dir: &Path,
) -> (bool, i32, String) {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let kind = installer_type
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| ext.clone());

    if kind == "zip" || kind == "7z" || ext == "zip" || ext == "7z" {
        if let Err(e) = fs::create_dir_all(portable_dir) {
            return (false, -1, format!("Không tạo được thư mục giải nén: {e}"));
        }
        return run_installer_process(
            "tar.exe",
            &[
                "-xf".to_string(),
                path.to_string_lossy().to_string(),
                "-C".to_string(),
                portable_dir.to_string_lossy().to_string(),
            ],
        );
    }

    if kind == "7z_sfx" {
        if let Err(e) = fs::create_dir_all(portable_dir) {
            return (
                false,
                -1,
                format!("Không tạo được thư mục giải nén 7z SFX: {e}"),
            );
        }
        return run_installer_process(
            &path.to_string_lossy(),
            &["-y".to_string(), format!("-o{}", portable_dir.display())],
        );
    }

    if kind == "portable" {
        if let Err(e) = fs::create_dir_all(portable_dir) {
            return (false, -1, format!("Không tạo được thư mục portable: {e}"));
        }
        let target = portable_dir.join(path.file_name().unwrap_or_default());
        return match fs::copy(path, &target) {
            Ok(_) => (
                true,
                0,
                format!("Đã chép tệp portable tới {}", target.display()),
            ),
            Err(e) => (false, -1, format!("Lỗi chép tệp portable: {e}")),
        };
    }

    if ext == "msi" || kind == "msi" {
        let mut args = vec![
            "/i".to_string(),
            path.to_string_lossy().to_string(),
            "/passive".to_string(),
            "/norestart".to_string(),
        ];
        if let Some(dir) = custom_dir {
            args.push(format!("INSTALLDIR={dir}"));
        }
        return run_installer_process("msiexec.exe", &args);
    }

    let mut args = Vec::new();
    match kind.as_str() {
        "inno" => {
            args.push("/VERYSILENT".to_string());
            args.push("/SUPPRESSMSGBOXES".to_string());
            args.push("/NORESTART".to_string());
            if let Some(dir) = custom_dir {
                args.push(format!("/DIR={dir}"));
            }
        }
        "nullsoft" => {
            args.push("/S".to_string());
            if let Some(dir) = custom_dir {
                args.push(format!("/D={dir}"));
            }
        }
        "wix" | "burn" => {
            args.push("/quiet".to_string());
            args.push("/norestart".to_string());
        }
        _ => {
            args.push("/S".to_string());
        }
    }
    run_installer_process(&path.to_string_lossy(), &args)
}

fn run_installer_process(program: &str, args: &[String]) -> (bool, i32, String) {
    match command_hidden(program).args(args).output() {
        Ok(out) => {
            let code = out.status.code().unwrap_or(-1);
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let ok = out.status.success() || code == 3010;
            let msg = if stderr.is_empty() {
                if stdout.is_empty() {
                    format!("Exit code {code}")
                } else {
                    stdout
                }
            } else {
                format!("{stdout} {stderr}").trim().to_string()
            };
            (ok, code, msg)
        }
        Err(e) => (false, -1, format!("Lỗi chạy bộ cài: {e}")),
    }
}
