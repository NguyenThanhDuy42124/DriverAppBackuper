use crate::logger::AppLogger;
use crate::models::{AppEntry, CliPathCheckItem, CliPathStatus};
use crate::path_env::{add_user_path_entry_with_undo, build_fresh_effective_path, expand_env_vars};
use crate::system::command_hidden;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub fn known_cli_specs_for_app(app_id: &str) -> Vec<(&'static str, Vec<&'static str>)> {
    let lower = app_id.to_ascii_lowercase();
    match lower.as_str() {
        "git.git" | "scoop/main/git" => vec![(
            "git",
            vec![
                r"%ProgramFiles%\Git\cmd\git.exe",
                r"%LocalAppData%\Programs\Git\cmd\git.exe",
            ],
        )],
        "openjs.nodejs" | "openjs.nodejs.lts" | "scoop/main/nodejs" => {
            vec![("node", vec![r"%ProgramFiles%\nodejs\node.exe"])]
        }
        "rustlang.rustup" => vec![("cargo", vec![r"%USERPROFILE%\.cargo\bin\cargo.exe"])],
        "golang.go" | "scoop/main/go" => vec![("go", vec![r"%ProgramFiles%\Go\bin\go.exe"])],
        "microsoft.visualstudiocode" => vec![(
            "code",
            vec![
                r"%LocalAppData%\Programs\Microsoft VS Code\bin\code.cmd",
                r"%ProgramFiles%\Microsoft VS Code\bin\code.cmd",
            ],
        )],
        "7zip.7zip" | "scoop/main/7zip" => vec![("7z", vec![r"%ProgramFiles%\7-Zip\7z.exe"])],
        "github.cli" | "scoop/main/gh" => {
            vec![("gh", vec![r"%ProgramFiles%\GitHub CLI\gh.exe"])]
        }
        _ => Vec::new(),
    }
}

pub fn resolve_command_in_path_list(command: &str, path_entries: &[String]) -> Option<PathBuf> {
    let candidates = if command.to_ascii_lowercase().ends_with(".exe")
        || command.to_ascii_lowercase().ends_with(".cmd")
        || command.to_ascii_lowercase().ends_with(".bat")
    {
        vec![command.to_string()]
    } else {
        vec![
            format!("{command}.exe"),
            format!("{command}.cmd"),
            format!("{command}.bat"),
        ]
    };

    for dir in path_entries {
        let expanded = expand_env_vars(dir);
        let dir_path = Path::new(&expanded);
        if !dir_path.is_dir() {
            continue;
        }
        for cand in &candidates {
            let full = dir_path.join(cand);
            if full.is_file() {
                return Some(full);
            }
        }
    }
    None
}

pub fn evaluate_cli_command(
    app_id: &str,
    app_name: &str,
    command: &str,
    candidate_exe_paths: &[PathBuf],
    fresh_path_entries: &[String],
) -> CliPathCheckItem {
    let resolved = resolve_command_in_path_list(command, fresh_path_entries);
    let verified_exe = candidate_exe_paths.iter().find(|p| p.is_file()).cloned();
    let verified_bin_dir = verified_exe
        .as_ref()
        .and_then(|p| p.parent())
        .map(|d| d.to_string_lossy().to_string());

    let (status, needs_update) = match (&resolved, &verified_exe) {
        (Some(res), Some(ver)) => {
            let res_dir = res
                .parent()
                .map(|p| p.to_string_lossy().to_ascii_lowercase());
            let ver_dir = ver
                .parent()
                .map(|p| p.to_string_lossy().to_ascii_lowercase());
            if res_dir == ver_dir {
                (CliPathStatus::Ok, false)
            } else {
                (CliPathStatus::PointingToOldLocation, true)
            }
        }
        (Some(_), None) => (CliPathStatus::Ok, false),
        (None, Some(_)) => (CliPathStatus::MissingFromPath, true),
        (None, None) => (CliPathStatus::NotDetected, false),
    };

    CliPathCheckItem {
        app_id: app_id.to_string(),
        app_name: app_name.to_string(),
        command: command.to_string(),
        found_in_path: resolved.is_some(),
        resolved_path: resolved.map(|p| p.to_string_lossy().to_string()),
        verified_exe_path: verified_exe.map(|p| p.to_string_lossy().to_string()),
        verified_bin_dir,
        status,
        needs_user_path_update: needs_update,
    }
}

pub fn verify_cli_commands_for_app(
    app: &AppEntry,
    custom_install_dir: Option<&Path>,
) -> Vec<CliPathCheckItem> {
    let fresh_entries = build_fresh_effective_path();
    let mut results = Vec::new();
    let mut seen_cmds = HashSet::new();

    for (cmd, patterns) in known_cli_specs_for_app(&app.id) {
        seen_cmds.insert(cmd.to_ascii_lowercase());
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Some(dir) = custom_install_dir {
            candidates.push(dir.join(format!("{cmd}.exe")));
            candidates.push(dir.join("bin").join(format!("{cmd}.exe")));
            candidates.push(dir.join("cmd").join(format!("{cmd}.exe")));
        }
        for pat in patterns {
            candidates.push(PathBuf::from(expand_env_vars(pat)));
        }
        let item = evaluate_cli_command(&app.id, &app.name, cmd, &candidates, &fresh_entries);
        if item.status != CliPathStatus::NotDetected {
            results.push(item);
        }
    }

    for cmd in &app.cli_commands {
        let clean = cmd.trim();
        if clean.is_empty() || !seen_cmds.insert(clean.to_ascii_lowercase()) {
            continue;
        }
        let mut candidates = Vec::new();
        if let Some(dir) = custom_install_dir {
            candidates.push(dir.join(format!("{clean}.exe")));
            candidates.push(dir.join("bin").join(format!("{clean}.exe")));
            candidates.push(dir.join("cmd").join(format!("{clean}.exe")));
            if let Some(ext_dir) = &app.extract_dir {
                let sub = dir.join(ext_dir);
                candidates.push(sub.join(format!("{clean}.exe")));
                candidates.push(sub.join("bin").join(format!("{clean}.exe")));
            }
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let sub = entry.path();
                    if sub.is_dir() {
                        candidates.push(sub.join(format!("{clean}.exe")));
                        candidates.push(sub.join("bin").join(format!("{clean}.exe")));
                    }
                }
            }
        }
        let item = evaluate_cli_command(&app.id, &app.name, clean, &candidates, &fresh_entries);
        if item.status != CliPathStatus::NotDetected {
            results.push(item);
        }
    }

    results
}

pub fn add_cli_dir_to_user_path_and_reverify(
    app_id: &str,
    app_name: &str,
    command: &str,
    bin_dir: &str,
    logger: &AppLogger,
) -> Result<CliPathCheckItem, String> {
    let bin_path = Path::new(bin_dir);
    if !bin_path.is_dir() {
        return Err(format!(
            "Thư mục chứa tệp thực thi không tồn tại: {bin_dir}"
        ));
    }

    add_user_path_entry_with_undo(bin_dir, logger)?;

    let fresh_entries = build_fresh_effective_path();
    let fresh_path_env = fresh_entries.join(";");
    let where_out = command_hidden("where.exe")
        .arg(command)
        .env("PATH", &fresh_path_env)
        .output();

    let resolved_in_fresh_env = where_out.ok().filter(|o| o.status.success()).and_then(|o| {
        String::from_utf8_lossy(&o.stdout)
            .lines()
            .next()
            .map(|l| PathBuf::from(l.trim()))
    });

    let candidates = [
        bin_path.join(format!("{command}.exe")),
        bin_path.join(format!("{command}.cmd")),
        bin_path.join(format!("{command}.bat")),
    ];
    let verified_exe = candidates.iter().find(|p| p.is_file()).cloned();

    let ok_in_new_env = resolved_in_fresh_env
        .as_ref()
        .and_then(|r| r.parent())
        .map(|p| p.to_string_lossy().eq_ignore_ascii_case(bin_dir))
        .unwrap_or(false);

    let status = if ok_in_new_env {
        CliPathStatus::Ok
    } else if resolved_in_fresh_env.is_some() {
        CliPathStatus::PointingToOldLocation
    } else {
        CliPathStatus::MissingFromPath
    };

    Ok(CliPathCheckItem {
        app_id: app_id.to_string(),
        app_name: app_name.to_string(),
        command: command.to_string(),
        found_in_path: resolved_in_fresh_env.is_some(),
        resolved_path: resolved_in_fresh_env.map(|p| p.to_string_lossy().to_string()),
        verified_exe_path: verified_exe.map(|p| p.to_string_lossy().to_string()),
        verified_bin_dir: Some(bin_dir.to_string()),
        status: status.clone(),
        needs_user_path_update: status != CliPathStatus::Ok,
    })
}
