use fast_restore_lib::app_data::{
    backup_app_data, default_zalo_user_data_dir, find_running_zalo_pids, is_blocked_app_data_path,
    is_blocked_zalo_installer_path, load_app_data_manifest, make_custom_candidate,
    make_zalo_data_candidate, restore_app_data_items, scan_app_data_presets,
};
use fast_restore_lib::apps::{
    compare_apps_against_installed, compute_sha256, download_scoop_package, evaluate_cli_command,
    is_symlink_or_reparse_point, list_registry_installed_apps, make_relative_path,
    parse_apps_backup_str, parse_scoop_manifest_json, parse_winget_list_output,
    resolve_app_installer_checked, resolve_relative_to_manifest, restore_apps,
    save_apps_manifest_v2, supports_custom_install_dir, verify_offline_installers,
};
use fast_restore_lib::bundle::{
    create_full_backup_bundle, inspect_backup_bundle, FullBackupRequest,
};
use fast_restore_lib::drivers::{
    build_lookup_hints, collect_inf_files_recursive, export_network_rescue_report,
    finalize_driver_item, parse_enum_drivers_text, parse_multi_sz_utf16,
};
use fast_restore_lib::http_client::parse_url;
use fast_restore_lib::logger::AppLogger;
use fast_restore_lib::models::{
    AppDataCategory, AppEntry, AppInstallRequestItem, CliPathStatus, CompareStatus,
    DriverDeviceItem, EncryptedVaultEnvelope, IntegrityState, PathPreviewStatus,
    RecentUsbSelection, SshVaultEntry, StorageDriveInfo, VaultPayload, WifiVaultEntry,
};
use fast_restore_lib::path_env::{
    evaluate_preview_with_exists, merge_path_entries, normalize_for_compare,
    resolve_target_reg_type_name, split_path_entries,
};
use fast_restore_lib::system::{normalize_windows_product_name, validate_official_url};
use fast_restore_lib::usb_rescue::{
    discover_rescue_usb_candidates, find_best_sdio_exe, find_best_storage_f6_dir,
    probe_directory_writable, rank_rescue_usb_candidates_with_probe, ProbedUsbLayout,
    SDIO_REL_EXE_PATH, STORAGE_F6_REL_DIR,
};
use fast_restore_lib::vault::{
    create_encrypted_vault_package, decrypt_vault_envelope, encrypt_vault_payload_with_params,
    list_ssh_candidates, list_wifi_profiles, load_and_decrypt_vault,
    resolve_target_ssh_account_sids, restore_single_ssh_file_with_ops,
    restore_vault_payload_to_target, verify_ssh_file_owner_only_dacl,
};
use fast_restore_lib::winpe::{
    discover_target_user_profiles, format_control_set_name, is_valid_windows_root,
    list_storage_drives, parse_dism_add_driver_counts, parse_dism_drivers_table,
};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

#[test]
fn test_winpe_partition_detection_and_dism_parsers() {
    let tmp = TempDir::new().unwrap();
    let sys_cfg = tmp.path().join("Windows").join("System32").join("config");
    fs::create_dir_all(&sys_cfg).unwrap();
    assert!(!is_valid_windows_root(tmp.path()));

    fs::write(sys_cfg.join("SOFTWARE"), b"regf").unwrap();
    fs::write(sys_cfg.join("SYSTEM"), b"regf").unwrap();
    fs::write(
        tmp.path()
            .join("Windows")
            .join("System32")
            .join("ntoskrnl.exe"),
        b"MZ",
    )
    .unwrap();
    assert!(is_valid_windows_root(tmp.path()));

    assert_eq!(format_control_set_name(1), "ControlSet001");
    assert_eq!(format_control_set_name(2), "ControlSet002");

    let users_dir = tmp.path().join("Users");
    fs::create_dir_all(users_dir.join("Alice")).unwrap();
    fs::write(users_dir.join("Alice").join("NTUSER.DAT"), b"regf").unwrap();
    fs::create_dir_all(users_dir.join("Bob")).unwrap();
    fs::create_dir_all(users_dir.join("Public")).unwrap();
    fs::create_dir_all(users_dir.join("Default")).unwrap();
    let profiles = discover_target_user_profiles(tmp.path());
    assert_eq!(profiles.len(), 1);
    assert_eq!(profiles[0].username, "Alice");
    assert!(!profiles[0].ntuser_dat_path.is_empty());

    let dism_table = "\
Deployment Image Servicing and Management tool
Version: 10.0.26100.1

Published Name | Original File Name | Inbox | Class Name | Provider Name | Date | Version
---------------+--------------------+-------+------------+---------------+------+--------
oem12.inf      | rt68cx21x64.inf    | No    | Net        | Realtek       | 5/8/2026 | 1168.30.508.2026
netrasa.inf    | netrasa.inf        | Yes   | Net        | Microsoft     | 6/21/2006 | 10.0.26100.1
";
    let parsed = parse_dism_drivers_table(dism_table);
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].published_name, "oem12.inf");
    assert!(!parsed[0].inbox);
    assert!(parsed[1].inbox);

    let add_out = "\
Searching for driver packages to install...
Found 2 driver package(s) to install.
Installing 1 of 2 - E:\\drivers\\net\\rt68.inf: The driver package was installed successfully.
Installing 2 of 2 - E:\\drivers\\bad\\broken.inf: Error - failed to install.
";
    let (added, failed) = parse_dism_add_driver_counts(add_out);
    assert_eq!(added, 1);
    assert_eq!(failed, 1);
}

#[test]
fn test_windows_11_normalization_and_url_checks() {
    assert_eq!(
        normalize_windows_product_name("Windows 10 Home", "26300"),
        "Windows 11 Home"
    );
    assert_eq!(
        normalize_windows_product_name("Windows 10 Pro", "19045"),
        "Windows 10 Pro"
    );
    assert!(validate_official_url(
        "https://www.catalog.update.microsoft.com/Search.aspx?q=PCI%5CVEN_10EC"
    )
    .is_ok());
    assert!(validate_official_url("https://untrusted.example.com/drv.exe").is_err());

    let parsed =
        parse_url("https://raw.githubusercontent.com/ScoopInstaller/Main/master/bucket/git.json")
            .unwrap();
    assert!(parsed.is_https);
    assert_eq!(parsed.host, "raw.githubusercontent.com");
    assert_eq!(parsed.port, 443);
}

#[test]
fn test_setupapi_driver_store_helpers_and_legacy_python_folder() {
    let utf16_multi = "PCI\\VEN_8086&DEV_51F0&CC_0280\0PCI\\VEN_8086&DEV_51F0\0\0";
    let bytes: Vec<u8> = utf16_multi
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let parsed_hwids = parse_multi_sz_utf16(&bytes);
    assert_eq!(
        parsed_hwids,
        vec![
            r"PCI\VEN_8086&DEV_51F0&CC_0280".to_string(),
            r"PCI\VEN_8086&DEV_51F0".to_string()
        ]
    );

    let drivers_txt = "\
Microsoft PnP Utility

Published Name:     oem148.inf
Original Name:      rt68cx21x64.inf
Provider Name:      Realtek
Class Name:         Network adapters
Driver Version:     05/08/2026 1168.30.508.2026
Signer Name:        Microsoft Windows Hardware Compatibility Publisher
";
    let store = parse_enum_drivers_text(drivers_txt);
    let mut net_dev = DriverDeviceItem {
        device_name: "Realtek PCIe GbE Family Controller".to_string(),
        instance_id: r"PCI\VEN_10EC&DEV_8168\1".to_string(),
        class_name: "Net".to_string(),
        class_guid: String::new(),
        manufacturer: "Realtek".to_string(),
        provider_name: "Realtek".to_string(),
        status: "Started".to_string(),
        problem_code: None,
        problem_status: None,
        inf_name: "oem148.inf".to_string(),
        original_inf_name: String::new(),
        driver_version: String::new(),
        driver_date: String::new(),
        signer_name: String::new(),
        hardware_ids: vec![r"PCI\VEN_10EC&DEV_8168&CC_0200".to_string()],
        compatible_ids: Vec::new(),
        is_third_party: false,
        is_network: false,
        is_problem: false,
        has_missing_driver: false,
    };
    finalize_driver_item(&mut net_dev, &store);

    let mut missing_dev = DriverDeviceItem {
        device_name: "Network Controller".to_string(),
        instance_id: r"PCI\VEN_8086&DEV_51F0\2".to_string(),
        class_name: "Other devices".to_string(),
        class_guid: String::new(),
        manufacturer: String::new(),
        provider_name: String::new(),
        status: "Problem".to_string(),
        problem_code: Some("28".to_string()),
        problem_status: Some("0x0000001C".to_string()),
        inf_name: String::new(),
        original_inf_name: String::new(),
        driver_version: String::new(),
        driver_date: String::new(),
        signer_name: String::new(),
        hardware_ids: vec![r"PCI\VEN_8086&DEV_51F0&CC_0280".to_string()],
        compatible_ids: Vec::new(),
        is_third_party: false,
        is_network: false,
        is_problem: false,
        has_missing_driver: false,
    };
    finalize_driver_item(&mut missing_dev, &store);

    let devices = vec![net_dev, missing_dev];
    assert!(devices[0].is_third_party);
    assert!(devices[0].is_network);
    assert_eq!(devices[0].original_inf_name, "rt68cx21x64.inf");
    assert_eq!(devices[0].driver_version, "1168.30.508.2026");
    assert!(devices[1].is_problem);
    assert!(devices[1].has_missing_driver);
    assert!(devices[1].is_network);

    let hints = build_lookup_hints("Dell Inc.", &devices[1].hardware_ids[0]);
    assert!(hints
        .iter()
        .any(|h| h.url.contains("catalog.update.microsoft.com")));

    let tmp = TempDir::new().unwrap();
    let py_backup = tmp.path().join("drivers_backup_20260415_120000");
    fs::create_dir_all(py_backup.join("Realtek")).unwrap();
    fs::write(py_backup.join("Realtek").join("rt68.inf"), "[Version]").unwrap();
    assert_eq!(collect_inf_files_recursive(&py_backup).unwrap().len(), 1);

    let logger = AppLogger::new(tmp.path().join("test.log"));
    let report = export_network_rescue_report(tmp.path(), &devices, &logger).unwrap();
    assert!(Path::new(&report.txt_path).is_file());
    let rep_text = fs::read_to_string(&report.txt_path).unwrap();
    assert!(rep_text.contains("WinPE"));
    assert_eq!(
        inspect_backup_bundle(&py_backup, &logger)
            .unwrap()
            .driver_inf_count,
        1
    );
}

#[test]
fn test_scoop_catalog_legacy_python_json_and_relative_usb_paths() {
    // Tested script-free allowlist package (Main/ripgrep)
    let rg_json = r#"{
      "version": "14.1.1",
      "description": "Line-oriented search tool",
      "homepage": "https://github.com/BurntSushi/ripgrep",
      "license": "MIT",
      "architecture": {
        "64bit": {
          "url": "https://github.com/BurntSushi/ripgrep/releases/download/14.1.1/ripgrep-14.1.1-x86_64-pc-windows-msvc.zip",
          "hash": "sha256:0000000000000000000000000000000000000000000000000000000000000001",
          "extract_dir": "ripgrep-14.1.1-x86_64-pc-windows-msvc"
        }
      },
      "bin": "rg.exe"
    }"#;
    let rg = parse_scoop_manifest_json("ripgrep", "Main", rg_json).unwrap();
    assert_eq!(rg.version, "14.1.1");
    assert_eq!(rg.architecture, "64bit");
    assert_eq!(rg.installer_type, "zip");
    assert!(!rg.has_scripts);
    assert!(rg.depends.is_empty());
    assert!(rg.tested_supported);
    assert!(!rg.manual_only);
    assert!(rg.bin_commands.contains(&"rg".to_string()));

    // Scripted Scoop package (post_install -> Cài thủ công)
    let git_scripted_json = r#"{
      "version": "2.56.1",
      "description": "Distributed VCS",
      "homepage": "https://gitforwindows.org",
      "license": { "identifier": "GPL-2.0-only" },
      "architecture": {
        "64bit": {
          "url": "https://github.com/git-for-windows/git/releases/download/v2.56.1/PortableGit-2.56.1-64-bit.7z.exe#/dl.7z",
          "hash": "9dd04a608ceb5f6ab32a73709e0ecb159d211da71b697c45ff81f6dd0c6b49c7"
        }
      },
      "post_install": "Write-Host 'setup'",
      "bin": ["cmd\\git.exe", ["bin\\sh.exe", "sh"]]
    }"#;
    let scoop = parse_scoop_manifest_json("git", "Main", git_scripted_json).unwrap();
    assert_eq!(scoop.version, "2.56.1");
    assert_eq!(scoop.installer_type, "7z_sfx");
    assert!(scoop.has_scripts);
    assert!(scoop.manual_only);
    assert!(!scoop.tested_supported);
    assert!(scoop.support_reason.contains("Cài thủ công"));
    assert!(scoop.supports_custom_install_dir);
    assert!(scoop.bin_commands.contains(&"git".to_string()));
    assert!(scoop.bin_commands.contains(&"sh".to_string()));
    assert!(!supports_custom_install_dir(Some("msstore")));

    // Dependency Scoop package -> Cài thủ công
    let dep_json = r#"{
      "version": "1.0.0",
      "description": "Needs dep",
      "homepage": "https://example.org",
      "depends": "vcredist2022",
      "url": "https://example.org/app.zip",
      "hash": "1234"
    }"#;
    let dep_pkg = parse_scoop_manifest_json("customtool", "Extras", dep_json).unwrap();
    assert!(dep_pkg.manual_only);
    assert!(!dep_pkg.tested_supported);
    assert_eq!(dep_pkg.depends, vec!["vcredist2022".to_string()]);
    let tmp_dl = TempDir::new().unwrap();
    let dl_logger = AppLogger::new(tmp_dl.path().join("dl.log"));
    let blocked_dl = download_scoop_package(&dep_pkg, tmp_dl.path(), None, &dl_logger);
    assert!(blocked_dl.is_err());
    assert!(blocked_dl.unwrap_err().contains("Cài thủ công"));

    let winget_out = "\r- \rName                                    Id                                      Version        Available      Source\r\n------------------------------------------------------------------------------------------------------------\r\nGit                                     Git.Git                                 2.55.0         2.56.1         winget\r\nOld Plugin                              ARP\\Machine\\X86\\Plugin                  1.0                           \r\n";
    let parsed_wg = parse_winget_list_output(winget_out);
    assert_eq!(parsed_wg.len(), 2);
    assert!(parsed_wg[0].catalog_supported);
    assert!(!parsed_wg[1].catalog_supported);

    let legacy_json = r#"[
      {"name": "Git", "id": "Git.Git", "version": "2.55.0", "source": "winget", "status": "Installed"},
      {"name": "7-Zip", "id": "7zip.7zip", "version": "24.08", "source": "winget", "status": "Installed"},
      {"name": "Python 3.14", "id": "Python.Python.3.14", "version": "3.14.5", "source": "winget", "status": "Installed"},
      {"name": "Local", "id": "ARP\\Machine\\X86\\Local", "version": "1.0", "source": "", "status": "Installed"}
    ]"#;
    let (fmt, legacy_apps) = parse_apps_backup_str(legacy_json, None).unwrap();
    assert_eq!(fmt, "python_legacy_json");

    let mut match_git = parsed_wg[0].clone();
    match_git.version = "2.55.0".to_string();
    let mut mismatch_7z = parsed_wg[0].clone();
    mismatch_7z.id = "7zip.7zip".to_string();
    mismatch_7z.name = "7-Zip".to_string();
    mismatch_7z.version = "24.09".to_string();

    let compared = compare_apps_against_installed(legacy_apps, &[match_git, mismatch_7z]);
    assert_eq!(compared[0].compare_status, CompareStatus::Installed);
    assert_eq!(compared[1].compare_status, CompareStatus::VersionMismatch);
    assert_eq!(compared[2].compare_status, CompareStatus::NotInstalled);
    assert_eq!(compared[3].compare_status, CompareStatus::Unverified);

    // Move USB folder E: -> F: and verify relative installer + SHA256
    let tmp = TempDir::new().unwrap();
    let usb_e = tmp.path().join("DriveE");
    let inst_dir = usb_e.join("installers").join("scoop_git");
    fs::create_dir_all(&inst_dir).unwrap();
    let bin_file = inst_dir.join("PortableGit.7z.exe");
    fs::write(&bin_file, b"portable-git-payload").unwrap();
    let sha = compute_sha256(&bin_file).unwrap();

    let mut apps_v2 = vec![compared[0].clone()];
    apps_v2[0].installer_rel_path = Some(make_relative_path(&usb_e, &bin_file));
    apps_v2[0].installer_sha256 = Some(sha);
    apps_v2[0].installer_type = Some("7z_sfx".to_string());

    let logger = AppLogger::new(tmp.path().join("apps.log"));
    save_apps_manifest_v2(&apps_v2, &usb_e.join("apps-manifest.json"), &logger).unwrap();

    let usb_f = tmp.path().join("DriveF");
    fs::rename(&usb_e, &usb_f).unwrap();
    let raw_f = fs::read_to_string(usb_f.join("apps-manifest.json")).unwrap();
    let (_, loaded_f) = parse_apps_backup_str(&raw_f, Some(&usb_f)).unwrap();
    assert_eq!(
        resolve_relative_to_manifest(&usb_f, loaded_f[0].installer_rel_path.as_deref().unwrap())
            .unwrap(),
        usb_f
            .join("installers")
            .join("scoop_git")
            .join("PortableGit.7z.exe")
    );
    let checks = verify_offline_installers(&loaded_f, Some(&usb_f));
    assert_eq!(checks[0].integrity_state, IntegrityState::Verified);
}

#[test]
fn test_cli_path_check_and_path_merge_preview() {
    let tmp = TempDir::new().unwrap();
    let new_bin = tmp.path().join("new").join("bin");
    let old_bin = tmp.path().join("old").join("bin");
    fs::create_dir_all(&new_bin).unwrap();
    fs::create_dir_all(&old_bin).unwrap();
    let new_exe = new_bin.join("tool.exe");
    let old_exe = old_bin.join("tool.exe");
    fs::write(&new_exe, b"MZ").unwrap();
    fs::write(&old_exe, b"MZ").unwrap();

    let miss = evaluate_cli_command(
        "Test.Tool",
        "Tool",
        "tool",
        std::slice::from_ref(&new_exe),
        &[r"C:\Windows\System32".to_string()],
    );
    assert_eq!(miss.status, CliPathStatus::MissingFromPath);
    assert!(miss.needs_user_path_update);

    let stale = evaluate_cli_command(
        "Test.Tool",
        "Tool",
        "tool",
        std::slice::from_ref(&new_exe),
        &[old_bin.to_string_lossy().to_string()],
    );
    assert_eq!(stale.status, CliPathStatus::PointingToOldLocation);
    assert!(stale.needs_user_path_update);

    let ok = evaluate_cli_command(
        "Test.Tool",
        "Tool",
        "tool",
        std::slice::from_ref(&new_exe),
        &[new_bin.to_string_lossy().to_string()],
    );
    assert_eq!(ok.status, CliPathStatus::Ok);
    assert!(!ok.needs_user_path_update);

    let existing = split_path_entries(r"%SystemRoot%\System32;C:\Tools\Bin\");
    let (merged, added) = merge_path_entries(
        &existing,
        &[
            r"c:\tools\bin".to_string(),
            r"%USERPROFILE%\.cargo\bin".to_string(),
        ],
    );
    assert_eq!(added, 1);
    assert_eq!(merged.len(), 3);
    assert_eq!(normalize_for_compare(r"C:\Tools\Bin\"), r"c:\tools\bin");

    let preview = evaluate_preview_with_exists(
        &[
            r"C:\Tools\Bin".to_string(),
            r"C:\Users\OldUser\bin".to_string(),
            r"C:\Missing\bin".to_string(),
            r"C:\Valid\bin".to_string(),
        ],
        &existing,
        r"C:\Users\OldUser",
        r"C:\Users\NewUser",
        |p| {
            p.eq_ignore_ascii_case(r"C:\Valid\bin")
                || p.eq_ignore_ascii_case(r"C:\Users\NewUser\bin")
        },
    );
    assert_eq!(preview[0].status, PathPreviewStatus::AlreadyPresent);
    assert_eq!(preview[1].status, PathPreviewStatus::NeedsRemap);
    assert_eq!(preview[2].status, PathPreviewStatus::MissingDir);
    assert_eq!(preview[3].status, PathPreviewStatus::ReadyToAdd);

    assert_eq!(
        resolve_target_reg_type_name("REG_SZ", Some("REG_SZ"), r"C:\Tools\bin"),
        "REG_SZ"
    );
    assert_eq!(
        resolve_target_reg_type_name("REG_EXPAND_SZ", None, r"C:\Tools\bin"),
        "REG_EXPAND_SZ"
    );
    assert_eq!(
        resolve_target_reg_type_name("REG_SZ", Some("REG_SZ"), r"%USERPROFILE%\bin"),
        "REG_EXPAND_SZ"
    );
}

#[test]
fn test_app_data_presets_chrome_edge_exclusion_and_safe_bak_restore() {
    let tmp = TempDir::new().unwrap();
    let src_profile = tmp.path().join("SrcProfile");
    let dst_profile = tmp.path().join("DstProfile");
    let backup_out = tmp.path().join("UsbBackup").join("app-data");
    fs::create_dir_all(&src_profile).unwrap();
    fs::create_dir_all(&dst_profile).unwrap();

    // Presets: PowerToys + PowerShell + Windows Terminal
    let pt_dir = src_profile
        .join("AppData")
        .join("Local")
        .join("Microsoft")
        .join("PowerToys");
    fs::create_dir_all(&pt_dir).unwrap();
    fs::write(pt_dir.join("settings.json"), r#"{"theme":"dark"}"#).unwrap();

    let ps_dir = src_profile.join("Documents").join("PowerShell");
    fs::create_dir_all(&ps_dir).unwrap();
    fs::write(
        ps_dir.join("Microsoft.PowerShell_profile.ps1"),
        "fastfetch\n",
    )
    .unwrap();

    let wt_dir = src_profile
        .join("AppData")
        .join("Local")
        .join("Packages")
        .join("Microsoft.WindowsTerminal_8wekyb3d8bbwe")
        .join("LocalState");
    fs::create_dir_all(&wt_dir).unwrap();
    fs::write(wt_dir.join("settings.json"), r#"{"defaultProfile":"pwsh"}"#).unwrap();

    // Custom ChatGPT / Claude / Antigravity doc
    let doc_file = src_profile.join("Documents").join("chatgpt-export.json");
    fs::write(&doc_file, r#"{"conversations":[]}"#).unwrap();

    // Explicitly blocked browser / login / session paths
    let chrome_dir = src_profile
        .join("AppData")
        .join("Local")
        .join("Google")
        .join("Chrome")
        .join("User Data");
    let edge_dir = src_profile
        .join("AppData")
        .join("Local")
        .join("Microsoft")
        .join("Edge")
        .join("User Data");
    fs::create_dir_all(&chrome_dir).unwrap();
    fs::create_dir_all(&edge_dir).unwrap();
    fs::write(chrome_dir.join("Cookies"), b"secret-cookie").unwrap();
    assert!(is_blocked_app_data_path(&chrome_dir));
    assert!(is_blocked_app_data_path(&edge_dir));
    assert!(is_blocked_app_data_path(&chrome_dir.join("Cookies")));
    assert!(!is_blocked_app_data_path(&pt_dir));
    assert!(
        make_custom_candidate(&chrome_dir, Some(&src_profile), AppDataCategory::AppConfig).is_err()
    );

    let mut cands = scan_app_data_presets(&src_profile);
    assert!(cands
        .iter()
        .any(|c| c.preset_key == "powertoys" && c.exists));
    assert!(cands
        .iter()
        .any(|c| c.preset_key == "powershell_core" && c.exists));
    assert!(cands
        .iter()
        .any(|c| c.preset_key == "windows_terminal" && c.exists));
    cands.push(
        make_custom_candidate(&doc_file, Some(&src_profile), AppDataCategory::ReferenceDoc)
            .unwrap(),
    );

    let logger = AppLogger::new(tmp.path().join("appdata.log"));
    let selected: Vec<_> = cands.into_iter().filter(|c| c.exists).collect();
    let bres = backup_app_data(&selected, &backup_out, "Alice", "D:\\", &logger).unwrap();
    assert!(bres.copied_items >= 4);
    assert!(Path::new(&bres.manifest_path).is_file());

    // Pre-create conflicting file in destination to verify .bak creation before overwrite
    let dst_pt = dst_profile
        .join("AppData")
        .join("Local")
        .join("Microsoft")
        .join("PowerToys");
    fs::create_dir_all(&dst_pt).unwrap();
    fs::write(dst_pt.join("settings.json"), r#"{"theme":"old"}"#).unwrap();

    let (manifest, previews) =
        load_app_data_manifest(Path::new(&bres.manifest_path), &dst_profile).unwrap();
    assert_eq!(manifest.source_username, "Alice");
    assert!(previews.iter().any(|p| p.target_already_exists));

    let rres = restore_app_data_items(&previews, &logger).unwrap();
    assert_eq!(rres.failed_count, 0);
    assert!(rres.backup_created_count >= 1);
    let restored_pt = fs::read_to_string(dst_pt.join("settings.json")).unwrap();
    assert!(restored_pt.contains("dark"));
    let bak_exists = fs::read_dir(dst_pt.parent().unwrap())
        .unwrap()
        .flatten()
        .any(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.starts_with("PowerToys.bak-")
        });
    assert!(bak_exists);
}

#[cfg(windows)]
fn create_ntfs_junction(link: &Path, target: &Path) {
    let status = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .expect("run mklink /J")
        .status;
    assert!(
        status.success(),
        "failed creating NTFS junction {} -> {}",
        link.display(),
        target.display()
    );
}

#[cfg(windows)]
#[test]
fn test_path_containment_junction_guards_and_staging_preserves_target() {
    let tmp = TempDir::new().unwrap();
    let logger = AppLogger::new(tmp.path().join("sec.log"));

    let outside_dir = tmp.path().join("OutsideSystem");
    fs::create_dir_all(&outside_dir).unwrap();
    let outside_exe = outside_dir.join("evil.exe");
    fs::write(&outside_exe, b"outside").unwrap();

    // 1. apps::resolve_relative_to_manifest rejects traversal, absolute, UNC, drive prefix, ADS
    let backup_dir = tmp.path().join("BackupRoot");
    fs::create_dir_all(backup_dir.join("installers")).unwrap();
    for bad in [
        "",
        ".",
        "../OutsideSystem/evil.exe",
        "installers/../../OutsideSystem/evil.exe",
        r"C:\Windows\System32\cmd.exe",
        r"\\server\share\evil.exe",
        "installers/app.exe:stream",
    ] {
        assert!(
            resolve_relative_to_manifest(&backup_dir, bad).is_err(),
            "expected rejection for '{bad}'"
        );
    }

    // 2. apps manifest pointing outside via rel_path, abs_path, or NTFS junction must be blocked
    let junc_inst = backup_dir.join("installers").join("junc_out");
    create_ntfs_junction(&junc_inst, &outside_dir);
    assert!(is_symlink_or_reparse_point(&junc_inst));
    assert!(resolve_relative_to_manifest(&backup_dir, "installers/junc_out/evil.exe").is_err());

    let evil_app_manifest = format!(
        r#"{{
          "schemaVersion": 2,
          "createdAt": "2026-11-28T00:00:00Z",
          "sourceMachine": "PC",
          "scopesNote": "",
          "apps": [
            {{
              "name": "Traversal", "id": "Bad.Rel", "version": "1",
              "installedVersion": "", "availableVersion": "", "source": "winget",
              "manifestStatus": "Not installed", "compareStatus": "notInstalled",
              "catalogSupported": true, "ineligibleReason": null,
              "installerType": "portable", "supportsCustomInstallDir": true,
              "installerRelPath": "../OutsideSystem/evil.exe",
              "installerAbsPath": null, "installerSha256": null, "installerUrl": null,
              "downloadStatus": "Downloaded", "downloadReason": null,
              "cliCommands": [], "extractDir": null
            }},
            {{
              "name": "AbsOnly", "id": "Bad.Abs", "version": "1",
              "installedVersion": "", "availableVersion": "", "source": "winget",
              "manifestStatus": "Not installed", "compareStatus": "notInstalled",
              "catalogSupported": true, "ineligibleReason": null,
              "installerType": "portable", "supportsCustomInstallDir": true,
              "installerRelPath": null,
              "installerAbsPath": {}, "installerSha256": null, "installerUrl": null,
              "downloadStatus": "Downloaded", "downloadReason": null,
              "cliCommands": [], "extractDir": null
            }},
            {{
              "name": "JunctionApp", "id": "Bad.Junc", "version": "1",
              "installedVersion": "", "availableVersion": "", "source": "winget",
              "manifestStatus": "Not installed", "compareStatus": "notInstalled",
              "catalogSupported": true, "ineligibleReason": null,
              "installerType": "portable", "supportsCustomInstallDir": true,
              "installerRelPath": "installers/junc_out/evil.exe",
              "installerAbsPath": null, "installerSha256": null, "installerUrl": null,
              "downloadStatus": "Downloaded", "downloadReason": null,
              "cliCommands": [], "extractDir": null
            }}
          ]
        }}"#,
        serde_json::to_string(&outside_exe.to_string_lossy().to_string()).unwrap()
    );
    let apps_manifest_path = backup_dir.join("apps-manifest.json");
    fs::write(&apps_manifest_path, &evil_app_manifest).unwrap();
    let (_, parsed_bad_apps) =
        parse_apps_backup_str(&evil_app_manifest, Some(&backup_dir)).unwrap();
    for app in &parsed_bad_apps {
        assert_eq!(app.download_status.as_deref(), Some("BlockedPath"));
        assert!(app.installer_abs_path.is_none());
        assert!(resolve_app_installer_checked(app, Some(&backup_dir)).is_err());
    }
    let reqs: Vec<AppInstallRequestItem> = parsed_bad_apps
        .into_iter()
        .map(|app| AppInstallRequestItem {
            app,
            install_dir: None,
        })
        .collect();
    let rsum = restore_apps(reqs, true, true, Some(&apps_manifest_path), &logger).unwrap();
    assert_eq!(rsum.installed_count, 0);
    assert_eq!(rsum.failed_count, 3);
    assert!(rsum
        .items
        .iter()
        .all(|it| it.message.contains("Từ chối đường dẫn")));

    // Also test direct raw manifest without going through parse_apps_backup_str sanitization
    let raw_unparsed: fast_restore_lib::models::AppManifestV2 =
        serde_json::from_str(&evil_app_manifest).unwrap();
    let direct_checks = verify_offline_installers(&raw_unparsed.apps, Some(&backup_dir));
    assert_eq!(direct_checks.len(), 3);
    assert!(direct_checks
        .iter()
        .all(|c| c.file_path.contains("[BỊ CHẶN]")));

    // 3. bundle::inspect_backup_bundle must ignore escaping relative paths
    let bad_bundle_json = r#"{
      "schemaVersion": 2,
      "createdAt": "2026-11-28T00:00:00Z",
      "systemInfo": {
        "runtimeMode": "bootedWindows", "isWinpe": false, "manufacturer": "M", "model": "X",
        "osName": "Windows 11", "editionId": "Pro", "displayVersion": "24H2", "buildNumber": "26100",
        "ubr": 1, "architecture": "x64", "isAdmin": false, "wingetAvailable": false,
        "wingetVersion": null, "userProfile": "C:\\Users\\A", "username": "A", "logFilePath": ""
      },
      "driversRelDir": "../OutsideSystem",
      "networkRescueRelDir": null,
      "appsManifestRelPath": null,
      "appDataManifestRelPath": null,
      "pathBackupRelPath": null,
      "hardwareReportRelPath": null
    }"#;
    fs::write(backup_dir.join("fastrestore-bundle.json"), bad_bundle_json).unwrap();
    let inspected = inspect_backup_bundle(&backup_dir, &logger).unwrap();
    assert!(inspected.drivers_dir.is_none());

    // 4. app_data::load_app_data_manifest traversal & junction rejection
    let ad_dir = tmp.path().join("AppDataBk");
    fs::create_dir_all(ad_dir.join("items").join("00_pt")).unwrap();
    let target_profile = tmp.path().join("DstProf");
    fs::create_dir_all(&target_profile).unwrap();

    let bad_ad_manifest = r#"{
      "schemaVersion": 2,
      "createdAt": "2026-11-28T00:00:00Z",
      "sourceUsername": "A",
      "sourcePartition": "C:\\",
      "excludedNote": "",
      "items": [{
        "id": "evil", "presetKey": "custom", "name": "Evil", "category": "appConfig",
        "isDir": true, "relBackupPath": "../OutsideSystem",
        "targetRelToProfile": "../../OutsideSystem", "originalSourcePath": "",
        "fileCount": 1, "sizeBytes": 1
      }]
    }"#;
    let ad_manifest_path = ad_dir.join("app-data-manifest.json");
    fs::write(&ad_manifest_path, bad_ad_manifest).unwrap();
    assert!(load_app_data_manifest(&ad_manifest_path, &target_profile).is_err());

    // 5. Copy-time nested junction inside backup preserves existing destination via temporary staging
    let pt_bk_dir = ad_dir.join("items").join("00_pt").join("PowerToys");
    fs::create_dir_all(&pt_bk_dir).unwrap();
    fs::write(pt_bk_dir.join("a_good.json"), r#"{"ok":true}"#).unwrap();
    let valid_ad_manifest = r#"{
      "schemaVersion": 2,
      "createdAt": "2026-11-28T00:00:00Z",
      "sourceUsername": "A",
      "sourcePartition": "C:\\",
      "excludedNote": "",
      "items": [{
        "id": "pt", "presetKey": "powertoys", "name": "PowerToys", "category": "appConfig",
        "isDir": true, "relBackupPath": "items/00_pt/PowerToys",
        "targetRelToProfile": "AppData/Local/Microsoft/PowerToys", "originalSourcePath": "",
        "fileCount": 1, "sizeBytes": 11
      }]
    }"#;
    fs::write(&ad_manifest_path, valid_ad_manifest).unwrap();

    let dst_pt = target_profile
        .join("AppData")
        .join("Local")
        .join("Microsoft")
        .join("PowerToys");
    fs::create_dir_all(&dst_pt).unwrap();
    fs::write(dst_pt.join("settings.json"), r#"{"theme":"keep-intact"}"#).unwrap();

    // Load while valid, then inject hidden NTFS junction inside backup BEFORE restore copy executes
    let (_, previews) = load_app_data_manifest(&ad_manifest_path, &target_profile).unwrap();
    create_ntfs_junction(&pt_bk_dir.join("z_nested_junc"), &outside_dir);

    let res = restore_app_data_items(&previews, &logger).unwrap();
    assert_eq!(res.restored_count, 0);
    assert_eq!(res.failed_count, 1);
    assert_eq!(res.backup_created_count, 0);

    // Existing app data at destination must remain completely intact (not moved to .bak, no partial a_good.json)
    let kept = fs::read_to_string(dst_pt.join("settings.json")).unwrap();
    assert_eq!(kept, r#"{"theme":"keep-intact"}"#);
    assert!(!dst_pt.join("a_good.json").exists());
    let parent_names: Vec<String> = fs::read_dir(dst_pt.parent().unwrap())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(parent_names, vec!["PowerToys".to_string()]);
}

#[cfg(windows)]
#[test]
fn test_live_windows_readonly_queries() {
    use fast_restore_lib::drivers::list_devices;
    use fast_restore_lib::path_env::capture_path_snapshot;
    use fast_restore_lib::system::get_system_info;
    use fast_restore_lib::winpe::{discover_windows_partitions, list_storage_drives};

    let tmp = TempDir::new().unwrap();
    let logger = AppLogger::new(tmp.path().join("live.log"));

    let sys = get_system_info(&logger);
    assert!(!sys.os_name.is_empty());
    assert!(!sys.build_number.is_empty());
    assert!(!sys.architecture.is_empty());

    let drives = list_storage_drives();
    assert!(!drives.is_empty());
    assert!(drives.iter().any(|d| d.is_system_drive));

    let parts = discover_windows_partitions(false);
    assert!(!parts.is_empty());
    assert!(!parts[0].user_profiles.is_empty());

    let devices = list_devices(&logger).unwrap();
    assert!(!devices.is_empty());
    assert!(devices.iter().any(|d| d.is_network));

    let reg_apps = list_registry_installed_apps();
    assert!(!reg_apps.is_empty());

    let path_snap = capture_path_snapshot().unwrap();
    assert!(!path_snap.system_path.entries.is_empty());
}

#[test]
fn test_driver_store_classification_and_export_scopes() {
    use fast_restore_lib::drivers::{
        build_driver_export_plan, build_store_packages_from_map, parse_enum_drivers_text,
    };
    use fast_restore_lib::models::{
        DriverBackupManifest, DriverBackupScope, DriverExportStatus, DriverPackageGroup,
        DriverScanSnapshot,
    };

    let sample = "\
Published Name : oem148.inf
Original Name  : rt640x64.inf
Provider Name  : Realtek
Class Name     : Net
Class GUID     : {4d36e972-e325-11ce-bfc1-08002be10318}
Driver Version : 07/20/2022 1125.10.720.2022
Signer Name    : Microsoft Windows Hardware Compatibility Publisher

Published Name : oem164.inf
Original Name  : netwtw10.inf
Provider Name  : Intel
Class Name     : Net
Class GUID     : {4d36e972-e325-11ce-bfc1-08002be10318}
Driver Version : 03/28/2023 22.220.0.4
Signer Name    : Microsoft Windows Hardware Compatibility Publisher

Published Name : oem130.inf
Original Name  : vbaudio_cable64_win7.inf
Provider Name  : VB-Audio Software
Class Name     : MEDIA
Class GUID     : {4d36e96c-e325-11ce-bfc1-08002be10318}
Driver Version : 12/08/2014 1.0.3.5
Signer Name    : VB-Audio Software

Published Name : oem199.inf
Original Name  : dax_ext_detached.inf
Provider Name  : Dolby
Class Name     : Extension
Class GUID     : {e2f84ce7-8efa-411c-aa69-97454ca4cb57}
Extension ID   : {11112222-3333-4444-5555-666677778888}
Driver Version : 05/12/2023 3.30201.200.0
Signer Name    : Microsoft Windows Hardware Compatibility Publisher

Published Name : oem205.inf
Original Name  : orphaned_legacy.inf
Provider Name  : ThirdPartyVendor
Class Name     : Unknown
Driver Version : 01/15/2021 1.2.3.4
Signer Name    : ThirdPartyVendor
";

    let store_map = parse_enum_drivers_text(sample);
    assert_eq!(store_map.len(), 5);
    assert_eq!(store_map["oem199.inf"].class_name, "Extension");
    assert_eq!(
        store_map["oem199.inf"].extension_id,
        "{11112222-3333-4444-5555-666677778888}"
    );

    let devices = vec![
        DriverDeviceItem {
            instance_id: r"PCI\VEN_10EC&DEV_8168\4&1".to_string(),
            device_name: "Realtek PCIe GbE Family Controller".to_string(),
            class_name: "Net".to_string(),
            class_guid: "{4d36e972-e325-11ce-bfc1-08002be10318}".to_string(),
            manufacturer: "Realtek".to_string(),
            status: "Started".to_string(),
            problem_code: None,
            problem_status: None,
            inf_name: "oem148.inf".to_string(),
            original_inf_name: "rt640x64.inf".to_string(),
            provider_name: "Realtek".to_string(),
            driver_version: "1125.10.720.2022".to_string(),
            driver_date: "07/20/2022".to_string(),
            signer_name: "Microsoft".to_string(),
            hardware_ids: vec![r"PCI\VEN_10EC&DEV_8168".to_string()],
            compatible_ids: Vec::new(),
            is_third_party: true,
            is_network: true,
            is_problem: false,
            has_missing_driver: false,
        },
        DriverDeviceItem {
            instance_id: r"PCI\VEN_8086&DEV_06F0\3&1".to_string(),
            device_name: "Intel(R) Wi-Fi 6 AX201 160MHz".to_string(),
            class_name: "Net".to_string(),
            class_guid: "{4d36e972-e325-11ce-bfc1-08002be10318}".to_string(),
            manufacturer: "Intel Corporation".to_string(),
            status: "Started".to_string(),
            problem_code: None,
            problem_status: None,
            inf_name: "oem164.inf".to_string(),
            original_inf_name: "netwtw10.inf".to_string(),
            provider_name: "Intel".to_string(),
            driver_version: "22.220.0.4".to_string(),
            driver_date: "03/28/2023".to_string(),
            signer_name: "Microsoft".to_string(),
            hardware_ids: vec![r"PCI\VEN_8086&DEV_06F0".to_string()],
            compatible_ids: Vec::new(),
            is_third_party: true,
            is_network: true,
            is_problem: false,
            has_missing_driver: false,
        },
        DriverDeviceItem {
            instance_id: r"ROOT\MEDIA\0001".to_string(),
            device_name: "VB-Audio Virtual Cable".to_string(),
            class_name: "MEDIA".to_string(),
            class_guid: "{4d36e96c-e325-11ce-bfc1-08002be10318}".to_string(),
            manufacturer: "VB-Audio Software".to_string(),
            status: "Started".to_string(),
            problem_code: None,
            problem_status: None,
            inf_name: "oem130.inf".to_string(),
            original_inf_name: "vbaudio_cable64_win7.inf".to_string(),
            provider_name: "VB-Audio Software".to_string(),
            driver_version: "1.0.3.5".to_string(),
            driver_date: "12/08/2014".to_string(),
            signer_name: "VB-Audio Software".to_string(),
            hardware_ids: vec!["VBAudioVACWDM".to_string()],
            compatible_ids: Vec::new(),
            is_third_party: true,
            is_network: false,
            is_problem: false,
            has_missing_driver: false,
        },
    ];

    let packages = build_store_packages_from_map(&store_map, &devices);
    assert_eq!(packages.len(), 5);

    let find_pkg = |inf: &str| packages.iter().find(|p| p.published_inf == inf).unwrap();
    assert_eq!(find_pkg("oem148.inf").group, DriverPackageGroup::Network);
    assert_eq!(find_pkg("oem164.inf").group, DriverPackageGroup::Network);

    let vb = find_pkg("oem130.inf");
    assert_eq!(vb.group, DriverPackageGroup::NonNetworkThirdParty);
    assert!(vb.attached_to_device);
    assert!(vb.is_virtual_or_addon);

    // Detached Extension and Unknown packages must stay Unclassified, NEVER NonNetworkThirdParty
    let ext = find_pkg("oem199.inf");
    assert!(!ext.attached_to_device);
    assert_eq!(ext.group, DriverPackageGroup::Unclassified);
    let unk = find_pkg("oem205.inf");
    assert!(!unk.attached_to_device);
    assert_eq!(unk.group, DriverPackageGroup::Unclassified);

    let snap = DriverScanSnapshot {
        devices,
        store_packages: packages,
    };
    let out_dir = Path::new(r"E:\USB_Backup\drivers");

    let net_plan = build_driver_export_plan(&snap, DriverBackupScope::NetworkOnly, &[], out_dir);
    let net_infs: Vec<&str> = net_plan
        .packages
        .iter()
        .map(|p| p.published_inf.as_str())
        .collect();
    assert_eq!(net_plan.unique_inf_count, 2);
    assert!(net_infs.contains(&"oem148.inf"));
    assert!(net_infs.contains(&"oem164.inf"));

    let non_net_plan =
        build_driver_export_plan(&snap, DriverBackupScope::ThirdPartyNonNetwork, &[], out_dir);
    let non_net_infs: Vec<&str> = non_net_plan
        .packages
        .iter()
        .map(|p| p.published_inf.as_str())
        .collect();
    assert_eq!(non_net_infs, vec!["oem130.inf"]);
    assert_eq!(non_net_plan.unclassified_excluded_count, 2);

    let all_plan = build_driver_export_plan(&snap, DriverBackupScope::AllThirdParty, &[], out_dir);
    assert_eq!(all_plan.unique_inf_count, 5);
    assert!(all_plan
        .packages
        .iter()
        .any(|p| p.published_inf == "oem199.inf"));

    let sel_plan = build_driver_export_plan(
        &snap,
        DriverBackupScope::SelectedOnly,
        &[
            "oem130.inf".to_string(),
            "OEM130.INF".to_string(),
            "netr28x.inf".to_string(),
            "oem199.inf".to_string(),
        ],
        out_dir,
    );
    assert_eq!(sel_plan.unique_inf_count, 2);
    assert_eq!(sel_plan.pre_skipped.len(), 2);
    assert!(sel_plan
        .pre_skipped
        .iter()
        .all(|i| i.status == DriverExportStatus::Skipped));

    // Legacy v1 manifest without status/group/attached_to_device must still deserialize cleanly
    let legacy_json = r#"{
        "schemaVersion": 1,
        "createdAt": "2026-01-01T00:00:00Z",
        "mode": "selected",
        "systemManufacturer": "ASUS",
        "systemModel": "TUF",
        "osSummary": "Windows 11",
        "architecture": "x64",
        "exportedInfs": [{
            "infName": "oem12.inf",
            "originalInfName": "net.inf",
            "deviceNames": ["LAN"],
            "isNetwork": true,
            "success": true,
            "message": "ok"
        }],
        "devicesSnapshot": []
    }"#;
    let legacy: DriverBackupManifest = serde_json::from_str(legacy_json).unwrap();
    assert_eq!(legacy.exported_infs.len(), 1);
    assert_eq!(legacy.exported_infs[0].status, DriverExportStatus::Exported);
    assert!(legacy.exported_infs[0].group.is_none());
    assert!(legacy.exported_infs[0].attached_to_device.is_none());
}

#[cfg(windows)]
#[test]
fn test_live_windows_driver_store_snapshot_and_temp_export() {
    use fast_restore_lib::drivers::{export_drivers_direct, list_driver_snapshot};
    use fast_restore_lib::models::{DriverBackupManifest, DriverPackageGroup};

    let _ = ();
    let tmp = TempDir::new().unwrap();
    let logger = AppLogger::new(tmp.path().join("drv_store.log"));
    let snap = list_driver_snapshot(&logger).unwrap();
    assert!(!snap.store_packages.is_empty());
    assert!(snap
        .store_packages
        .iter()
        .any(|p| p.group == DriverPackageGroup::Network));

    if let Some(vb) = snap
        .store_packages
        .iter()
        .find(|p| p.display_name.to_ascii_lowercase().contains("vb-audio"))
    {
        assert_eq!(vb.group, DriverPackageGroup::NonNetworkThirdParty);
        assert!(vb.is_virtual_or_addon);
    }

    // Export 1 real small package (preferring VB-Audio if installed, else detached or first store pkg)
    // alongside duplicate + inbox INF into an isolated TempDir (read-only pnputil /export-driver).
    let target_pkg = snap
        .store_packages
        .iter()
        .find(|p| p.display_name.to_ascii_lowercase().contains("vb-audio"))
        .or_else(|| {
            snap.store_packages
                .iter()
                .find(|p| p.original_inf.eq_ignore_ascii_case("dcsddriver.inf"))
        })
        .unwrap_or(&snap.store_packages[0]);

    let out_dir = tmp.path().join("drv_export");
    let req_infs = vec![
        target_pkg.published_inf.clone(),
        target_pkg.published_inf.to_ascii_uppercase(),
        "hdaudio.inf".to_string(),
    ];
    let res = export_drivers_direct(&req_infs, &out_dir, "selected", false, &logger).unwrap();
    assert_eq!(res.exported_count, 1);
    assert_eq!(res.skipped_count, 2);
    assert_eq!(res.failed_count, 0);
    assert!(Path::new(&res.manifest_path).exists());

    let parsed: DriverBackupManifest =
        serde_json::from_str(&std::fs::read_to_string(&res.manifest_path).unwrap()).unwrap();
    assert_eq!(parsed.exported_infs.len(), 3);
    let exported_files = collect_inf_files_recursive(&out_dir).unwrap();
    assert!(!exported_files.is_empty());
}

#[test]
fn test_part2_powertoys_cli_lock_skip_and_live_preset() {
    let tmp = TempDir::new().unwrap();
    let prof = tmp.path().join("profile");
    let pt_dir = prof
        .join("AppData")
        .join("Local")
        .join("Microsoft")
        .join("PowerToys");
    let fz_dir = pt_dir.join("modules").join("FancyZones");
    fs::create_dir_all(&fz_dir).unwrap();
    fs::write(pt_dir.join("settings.json"), br#"{"theme":"dark"}"#).unwrap();
    fs::write(pt_dir.join("settings.json.cli-lock"), b"lock").unwrap();
    fs::write(fz_dir.join("settings.json"), br#"{"zones":2}"#).unwrap();
    fs::write(fz_dir.join("settings.json.cli-lock"), b"lock").unwrap();

    let logger = AppLogger::new(tmp.path().join("pt.log"));
    let presets: Vec<_> = scan_app_data_presets(&prof)
        .into_iter()
        .filter(|c| c.exists && c.preset_key == "powertoys")
        .collect();
    assert_eq!(presets.len(), 1);
    assert_eq!(presets[0].file_count, Some(2));

    let out_dir = tmp.path().join("pt_out");
    let res = backup_app_data(&presets, &out_dir, "tester", "C:", &logger).unwrap();
    assert_eq!(res.copied_items, 1);
    assert_eq!(res.failed_count, 0);
    assert!(!res.partial_success);
    assert_eq!(res.total_files, 2);

    let (manifest, _) = load_app_data_manifest(Path::new(&res.manifest_path), &prof).unwrap();
    assert_eq!(manifest.items.len(), 1);
    let copied_root = out_dir.join(&manifest.items[0].rel_backup_path);
    assert!(copied_root.join("settings.json").is_file());
    assert!(!copied_root.join("settings.json.cli-lock").exists());
    assert!(copied_root
        .join("modules")
        .join("FancyZones")
        .join("settings.json")
        .is_file());
    assert!(!copied_root
        .join("modules")
        .join("FancyZones")
        .join("settings.json.cli-lock")
        .exists());

    // Live check on host PowerToys folder (read-only copy into TempDir)
    if let Some(real_prof) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        let live_pt: Vec<_> = scan_app_data_presets(&real_prof)
            .into_iter()
            .filter(|c| c.exists && c.preset_key == "powertoys")
            .collect();
        if !live_pt.is_empty() {
            let live_out = tmp.path().join("live_pt_out");
            let live_res = backup_app_data(&live_pt, &live_out, "live", "C:", &logger).unwrap();
            assert_eq!(live_res.failed_count, 0);
            assert_eq!(live_res.copied_items, 1);
        }
    }
}

#[cfg(windows)]
#[test]
fn test_part2_app_data_real_os_lock_partial_backup_and_bundle() {
    use std::os::windows::fs::OpenOptionsExt;

    let tmp = TempDir::new().unwrap();
    let prof = tmp.path().join("profile");
    let pt_dir = prof
        .join("AppData")
        .join("Local")
        .join("Microsoft")
        .join("PowerToys");
    let ff_dir = prof.join("AppData").join("Roaming").join("fastfetch");
    let docs_dir = prof.join("Documents");
    fs::create_dir_all(&pt_dir).unwrap();
    fs::create_dir_all(&ff_dir).unwrap();
    fs::create_dir_all(&docs_dir).unwrap();

    let locked_pt_settings = pt_dir.join("settings.json");
    fs::write(&locked_pt_settings, br#"{"active":true}"#).unwrap();
    fs::write(pt_dir.join("settings.json.cli-lock"), b"temp").unwrap();
    fs::write(ff_dir.join("config.jsonc"), br#"{"logo":"windows"}"#).unwrap();
    let note_file = docs_dir.join("notes.md");
    fs::write(&note_file, b"# Recovery checklist").unwrap();

    // Hold exclusive share_mode(0) lock on PowerToys settings.json
    let _lock_handle = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(&locked_pt_settings)
        .unwrap();

    let mut cands: Vec<_> = scan_app_data_presets(&prof)
        .into_iter()
        .filter(|c| c.exists)
        .collect();
    let custom =
        make_custom_candidate(&note_file, Some(&prof), AppDataCategory::ReferenceDoc).unwrap();
    cands.push(custom);
    assert_eq!(cands.len(), 3);

    let dest_root = tmp.path().join("usb_dest");
    fs::create_dir_all(&dest_root).unwrap();
    let logger = AppLogger::new(tmp.path().join("partial.log"));

    let sample_app = AppEntry {
        name: "Git".to_string(),
        id: "Git.Git".to_string(),
        version: "2.49.0".to_string(),
        installed_version: "2.49.0".to_string(),
        available_version: String::new(),
        source: "winget".to_string(),
        manifest_status: "Installed".to_string(),
        compare_status: CompareStatus::Installed,
        catalog_supported: true,
        ineligible_reason: None,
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
    };

    let summary = create_full_backup_bundle(
        FullBackupRequest {
            output_root: dest_root.to_string_lossy().to_string(),
            include_drivers: false,
            include_network_rescue: false,
            include_apps: true,
            include_app_data: true,
            include_path: false,
            include_secrets_vault: false,
            selected_driver_infs: Vec::new(),
            selected_apps: vec![sample_app],
            selected_app_data: cands,
            selected_wifi_profiles: Vec::new(),
            selected_ssh_files: Vec::new(),
            vault_password: None,
            source_username: "tester".to_string(),
            source_partition: "C:".to_string(),
        },
        &logger,
    )
    .unwrap();

    assert!(summary.partial_success);
    assert_eq!(summary.apps_saved, 1);
    assert_eq!(summary.app_installers_saved, 0);
    assert_eq!(summary.app_data_saved, 2);
    assert_eq!(summary.app_data_failed, 1);
    assert!(summary
        .warnings
        .iter()
        .any(|w| w.contains("Thoát PowerToys rồi thử lại")));

    let bundle_path = Path::new(&summary.bundle_dir);
    let pt_idx_dir = bundle_path
        .join("app-data")
        .join("items")
        .join("00_powertoys");
    assert!(
        !pt_idx_dir.exists(),
        "Failed PowerToys item directory must be cleaned up"
    );

    let inspected = inspect_backup_bundle(bundle_path, &logger).unwrap();
    assert_eq!(inspected.apps_count, 1);
    assert_eq!(inspected.app_installers_count, 0);
    assert_eq!(inspected.app_data_count, 2);
    assert!(inspected.app_data_manifest_path.is_some());
}

#[test]
fn test_part2_zalo_guard_and_personal_folder_size_preview() {
    let tmp = TempDir::new().unwrap();
    let prof = tmp.path().join("profile");
    let zalo_prog = prof
        .join("AppData")
        .join("Local")
        .join("Programs")
        .join("Zalo");
    let zalo_data = prof.join("AppData").join("Roaming").join("ZaloData");
    fs::create_dir_all(&zalo_prog).unwrap();
    fs::create_dir_all(zalo_data.join("Account")).unwrap();
    fs::write(zalo_prog.join("Zalo.exe"), vec![b'M'; 128]).unwrap();
    fs::write(zalo_data.join("Account").join("db.sqlite"), vec![7u8; 512]).unwrap();

    // Must not auto-add Zalo to presets before full verification on fresh Windows
    let presets = scan_app_data_presets(&prof);
    assert!(presets.iter().all(|c| c.preset_key != "zalo_user_data"));

    // Program installer path must be blocked
    assert!(is_blocked_zalo_installer_path(&zalo_prog));
    assert!(!is_blocked_app_data_path(&zalo_data));
    assert!(make_zalo_data_candidate(&zalo_prog, Some(&prof)).is_err());
    assert!(make_custom_candidate(&zalo_prog, Some(&prof), AppDataCategory::AppConfig).is_err());

    // Roaming user data must succeed with exact preview file count & byte size
    let cand = make_zalo_data_candidate(&zalo_data, Some(&prof)).unwrap();
    assert_eq!(cand.preset_key, "zalo_user_data");
    assert_eq!(cand.file_count, Some(1));
    assert_eq!(cand.size_bytes, Some(512));

    // Read-only live system inspection (never modifies or kills live Zalo)
    let _ = find_running_zalo_pids();
    if let Some(real_prof) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        if let Some(real_zalo) = default_zalo_user_data_dir(&real_prof) {
            let live_preview = make_zalo_data_candidate(&real_zalo, Some(&real_prof)).unwrap();
            assert!(live_preview.exists);
            assert!(live_preview.size_bytes.is_some());
        }
    }
}

#[test]
fn test_part2_rescue_usb_ranking_serial_swap_and_live_volumes() {
    let drives = vec![
        StorageDriveInfo {
            drive_root: "C:\\".to_string(),
            label: "Windows".to_string(),
            volume_serial: "AAAA1111".to_string(),
            is_removable: false,
            is_system_drive: true,
            free_gb: 80.0,
            total_gb: 256.0,
        },
        StorageDriveInfo {
            drive_root: "F:\\".to_string(),
            label: "DOCS".to_string(),
            volume_serial: "BBBB2222".to_string(),
            is_removable: true,
            is_system_drive: false,
            free_gb: 30.0,
            total_gb: 64.0,
        },
        StorageDriveInfo {
            drive_root: "G:\\".to_string(),
            label: "USB-DATA".to_string(),
            volume_serial: "0E4A0D62".to_string(),
            is_removable: true,
            is_system_drive: false,
            free_gb: 45.0,
            total_gb: 64.0,
        },
    ];

    let recent = RecentUsbSelection {
        volume_serial: "0E4A0D62".to_string(),
        volume_label: "USB-DATA".to_string(),
        relative_backup_subdir: "Backups".to_string(),
    };

    let ranked = rank_rescue_usb_candidates_with_probe(&drives, Some(&recent), |d| {
        if d.drive_root.eq_ignore_ascii_case("G:\\") {
            ProbedUsbLayout {
                has_backups_dir: true,
                has_storage_f6_dir: true,
                storage_f6_dir: Some(format!("G:\\{STORAGE_F6_REL_DIR}")),
                sdio_exe_path: Some(format!("G:\\{SDIO_REL_EXE_PATH}")),
                is_exe_drive: true,
            }
        } else {
            ProbedUsbLayout::default()
        }
    });

    assert_eq!(ranked.len(), 2);
    assert_eq!(ranked[0].drive_root, "G:\\");
    assert!(ranked[0].matched_recent_serial);
    assert!(ranked[0].matched_recent_label);
    assert_eq!(ranked[0].suggested_backup_dir, r"G:\Backups");

    // Live read-only scan of mounted storage drives
    let live_drives = list_storage_drives();
    let live_cands = discover_rescue_usb_candidates(&live_drives, Some(&recent), None);
    let _ = find_best_storage_f6_dir(&live_cands);
    let _ = find_best_sdio_exe(&live_cands);
}

#[cfg(windows)]
#[test]
fn test_part2_blocked_destination_write_probe_and_acl_preserved() {
    use std::process::Command;

    struct AclResetGuard(PathBuf);
    impl Drop for AclResetGuard {
        fn drop(&mut self) {
            let _ = Command::new("icacls")
                .args([self.0.to_string_lossy().as_ref(), "/remove:d", "*S-1-1-0"])
                .output();
        }
    }

    let tmp = TempDir::new().unwrap();
    let locked_dir = tmp.path().join("protected_usb");
    fs::create_dir_all(&locked_dir).unwrap();

    let status = Command::new("icacls")
        .args([
            locked_dir.to_string_lossy().as_ref(),
            "/deny",
            "*S-1-1-0:(OI)(CI)(WD,AD,WEA,WA)",
        ])
        .output()
        .unwrap();
    assert!(status.status.success(), "icacls deny setup failed");
    let _acl_guard = AclResetGuard(locked_dir.clone());

    let probe = probe_directory_writable(&locked_dir);
    assert!(!probe.writable);
    assert!(probe
        .guidance
        .contains(&locked_dir.to_string_lossy().to_string()));
    assert!(probe.guidance.contains("DriveProtect"));

    let logger = AppLogger::new(tmp.path().join("blocked.log"));
    let err = create_full_backup_bundle(
        FullBackupRequest {
            output_root: locked_dir.to_string_lossy().to_string(),
            include_drivers: false,
            include_network_rescue: false,
            include_apps: false,
            include_app_data: false,
            include_path: false,
            include_secrets_vault: false,
            selected_driver_infs: Vec::new(),
            selected_apps: Vec::new(),
            selected_app_data: Vec::new(),
            selected_wifi_profiles: Vec::new(),
            selected_ssh_files: Vec::new(),
            vault_password: None,
            source_username: String::new(),
            source_partition: String::new(),
        },
        &logger,
    )
    .unwrap_err();
    assert!(err.contains("DriveProtect"));
    assert!(fs::read_dir(&locked_dir).unwrap().next().is_none());
}

#[test]
fn test_part2_encrypted_vault_argon2id_aesgcm_and_safety() {
    let tmp = TempDir::new().unwrap();
    let log_path = tmp.path().join("vault.log");
    let logger = AppLogger::new(log_path.clone());

    let src_prof = tmp.path().join("src_profile");
    let ssh_dir = src_prof.join(".ssh");
    fs::create_dir_all(&ssh_dir).unwrap();
    let priv_key = b"-----BEGIN OPENSSH PRIVATE KEY-----\nTEST_PRIVATE_SECRET\n-----END OPENSSH PRIVATE KEY-----\n";
    let cfg_bytes = b"Host rescue\n  HostName 10.0.0.1\n";
    fs::write(ssh_dir.join("id_ed25519"), priv_key).unwrap();
    fs::write(ssh_dir.join("config"), cfg_bytes).unwrap();

    let ssh_cands = list_ssh_candidates(&ssh_dir);
    assert_eq!(ssh_cands.len(), 2);
    assert!(ssh_cands
        .iter()
        .any(|s| s.file_name == "id_ed25519" && s.is_private_key));

    // Real SSH (+ live Wi-Fi profile if present) vault creation via TempDir ACL-restricted dir
    let live_wifi: Vec<_> = list_wifi_profiles().into_iter().take(1).collect();
    let vault_file = tmp
        .path()
        .join("bundle")
        .join("fastrestore-secrets.frvault");
    let temp_base = tmp.path().join("restricted_tmp");
    fs::create_dir_all(&temp_base).unwrap();
    let created = create_encrypted_vault_package(
        &live_wifi,
        &ssh_cands,
        &vault_file,
        "StrongPass!2026",
        Some(&temp_base),
        None,
        &logger,
    )
    .unwrap();
    assert_eq!(created.ssh_count, 2);
    assert!(vault_file.is_file());
    assert!(fs::read_dir(&temp_base).unwrap().next().is_none());

    // Wrong password rejected; right password decrypts
    assert!(load_and_decrypt_vault(&vault_file, "WrongPass").is_err());
    let decrypted = load_and_decrypt_vault(&vault_file, "StrongPass!2026").unwrap();
    assert_eq!(decrypted.ssh_files.len(), 2);

    // Deterministic synthetic Wi-Fi + SSH envelope for header/ciphertext tamper tests
    let payload = VaultPayload {
        created_at: "2026-11-30T12:00:00Z".to_string(),
        wifi_profiles: vec![WifiVaultEntry {
            profile_name: "OfficeSecretSSID".to_string(),
            interface_name: "Wi-Fi".to_string(),
            xml_content: "<WLANProfile><keyMaterial>SuperWifiSecret99</keyMaterial></WLANProfile>"
                .to_string(),
        }],
        ssh_files: vec![SshVaultEntry {
            file_name: "id_ed25519".to_string(),
            rel_path: ".ssh/id_ed25519".to_string(),
            content_hex: hex::encode(priv_key),
            is_private_key: true,
        }],
    };

    let env = encrypt_vault_payload_with_params(&payload, "VaultKey#123", 16_384, 2, 1).unwrap();
    let env_json = serde_json::to_string_pretty(&env).unwrap();
    assert!(!env_json.contains("OfficeSecretSSID"));
    assert!(!env_json.contains("SuperWifiSecret99"));
    assert!(!env_json.contains("TEST_PRIVATE_SECRET"));

    // Tamper ciphertext
    let mut bad_ct: EncryptedVaultEnvelope = serde_json::from_str(&env_json).unwrap();
    let mut ct_bytes = hex::decode(&bad_ct.ciphertext_hex).unwrap();
    ct_bytes[0] ^= 0xFF;
    bad_ct.ciphertext_hex = hex::encode(ct_bytes);
    assert!(decrypt_vault_envelope(&bad_ct, "VaultKey#123").is_err());

    // Tamper KDF salt header (bound in AAD)
    let mut bad_salt: EncryptedVaultEnvelope = serde_json::from_str(&env_json).unwrap();
    bad_salt.kdf.salt_hex = "00".repeat(16);
    assert!(decrypt_vault_envelope(&bad_salt, "VaultKey#123").is_err());

    // Tamper KDF memory param header (bound in AAD)
    let mut bad_mem: EncryptedVaultEnvelope = serde_json::from_str(&env_json).unwrap();
    bad_mem.kdf.memory_kib += 1024;
    assert!(decrypt_vault_envelope(&bad_mem, "VaultKey#123").is_err());

    let ok_payload = decrypt_vault_envelope(&env, "VaultKey#123").unwrap();
    assert_eq!(ok_payload.wifi_profiles[0].profile_name, "OfficeSecretSSID");

    // Restore to target profile with existing file -> must create .bak.* and defer Wi-Fi in WinPE
    let target_prof = tmp.path().join("target_profile");
    let target_ssh = target_prof.join(".ssh");
    fs::create_dir_all(&target_ssh).unwrap();
    fs::write(target_ssh.join("id_ed25519"), b"OLD_KEY").unwrap();
    let restore_res = restore_vault_payload_to_target(
        &ok_payload,
        &target_prof,
        true,
        true,
        true,
        Some(&temp_base),
        &logger,
    )
    .unwrap();
    assert_eq!(restore_res.ssh_restored, 1);
    assert_eq!(restore_res.wifi_imported, 0);
    let restored_key = target_ssh.join("id_ed25519");
    assert_eq!(fs::read(&restored_key).unwrap(), priv_key);
    let (target_sid, _) = resolve_target_ssh_account_sids(&target_prof).unwrap();
    verify_ssh_file_owner_only_dacl(&restored_key, &target_sid).unwrap();
    assert!(fs::read_dir(&target_ssh).unwrap().flatten().any(|e| e
        .file_name()
        .to_string_lossy()
        .starts_with("id_ed25519.bak.")));
    assert!(restore_res.messages.iter().any(|m| m.contains("WinPE")));

    // Zero secrets/passwords leaked to log
    let log_text = fs::read_to_string(&log_path).unwrap_or_default();
    assert!(!log_text.contains("StrongPass!2026"));
    assert!(!log_text.contains("TEST_PRIVATE_SECRET"));
    for w in &live_wifi {
        assert!(!log_text.contains(&w.profile_name));
    }
}

#[test]
fn test_ssh_restore_write_and_swap_errors_preserve_existing_key_and_acl() {
    use std::io::Write;

    let tmp = TempDir::new().unwrap();
    let target_prof = tmp.path().join("target_profile");
    let target_ssh = target_prof.join(".ssh");
    fs::create_dir_all(&target_ssh).unwrap();

    #[cfg(windows)]
    {
        // Grant broad inherited Users read access on .ssh directory to prove restored key ignores inheritance
        let _ = std::process::Command::new("icacls")
            .args([
                target_ssh.to_string_lossy().as_ref(),
                "/grant",
                "*S-1-5-32-545:(OI)(CI)(R)",
            ])
            .output();
    }

    let original_key = b"-----BEGIN OPENSSH PRIVATE KEY-----\nORIGINAL_KEY\n";
    let new_key = b"-----BEGIN OPENSSH PRIVATE KEY-----\nRESTORED_NEW_KEY\n";
    let dst_key = target_ssh.join("id_ed25519");
    fs::write(&dst_key, original_key).unwrap();

    // 1. Mid-write failure to restricted temp file must keep dst_key untouched and leave zero .bak / .tmp files
    let write_err = restore_single_ssh_file_with_ops(
        &target_prof,
        &target_ssh,
        "id_ed25519",
        new_key,
        "20261201_131500",
        |file, _data| {
            let _ = file.write_all(b"PARTIAL_BAD_KEY");
            Err("Simulated disk full during temp write".to_string())
        },
        |from, to| fs::rename(from, to).map_err(|e| e.to_string()),
    )
    .unwrap_err();
    assert!(write_err.contains("tệp đích giữ nguyên"));
    assert_eq!(fs::read(&dst_key).unwrap(), original_key);
    let entries_after_write_err: Vec<String> = fs::read_dir(&target_ssh)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(entries_after_write_err, vec!["id_ed25519".to_string()]);

    // 2. Replace/swap failure after creating .bak must roll .bak back to dst_key and wipe temp file
    let swap_err = restore_single_ssh_file_with_ops(
        &target_prof,
        &target_ssh,
        "id_ed25519",
        new_key,
        "20261201_131501",
        |file, data| file.write_all(data).map_err(|e| e.to_string()),
        |_from, _to| Err("Simulated atomic replace failure".to_string()),
    )
    .unwrap_err();
    assert!(swap_err.contains("hoàn tác bản cũ"));
    assert_eq!(fs::read(&dst_key).unwrap(), original_key);
    let entries_after_swap_err: Vec<String> = fs::read_dir(&target_ssh)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(entries_after_swap_err, vec!["id_ed25519".to_string()]);

    // 3. Successful restore preserves .bak, overwrites dst_key, and enforces protected target-only ACL
    let (restored_path, bak_opt) = restore_single_ssh_file_with_ops(
        &target_prof,
        &target_ssh,
        "id_ed25519",
        new_key,
        "20261201_131502",
        |file, data| file.write_all(data).map_err(|e| e.to_string()),
        |from, to| fs::rename(from, to).map_err(|e| e.to_string()),
    )
    .unwrap();
    assert_eq!(restored_path, dst_key);
    assert_eq!(fs::read(&dst_key).unwrap(), new_key);
    let bak_path = bak_opt.expect(".bak must be preserved after successful restore");
    assert_eq!(fs::read(&bak_path).unwrap(), original_key);
    assert!(!fs::read_dir(&target_ssh).unwrap().flatten().any(|e| e
        .file_name()
        .to_string_lossy()
        .starts_with(".fastrestore-ssh-tmp-")));

    let (target_sid, _) = resolve_target_ssh_account_sids(&target_prof).unwrap();
    verify_ssh_file_owner_only_dacl(&dst_key, &target_sid).unwrap();

    #[cfg(windows)]
    {
        let out = std::process::Command::new("icacls")
            .arg(dst_key.to_string_lossy().as_ref())
            .output()
            .unwrap();
        assert!(out.status.success());
        let stdout = String::from_utf8_lossy(&out.stdout);
        let path_str = dst_key.to_string_lossy();
        let ace_section = stdout.strip_prefix(path_str.as_ref()).unwrap_or(&stdout);
        let ace_lines: Vec<&str> = ace_section
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && l.contains(':'))
            .collect();
        assert_eq!(
            ace_lines.len(),
            1,
            "Expected exactly 1 ACE on restored SSH key, got:\n{stdout}"
        );
        let ace_upper = ace_lines[0].to_ascii_uppercase();
        assert!(
            ace_upper.ends_with(":(F)")
                && !ace_upper.contains("BUILTIN\\USERS")
                && !ace_upper.contains("EVERYONE")
                && !ace_upper.contains("AUTHENTICATED USERS")
                && !ace_upper.contains("(I)"),
            "Unexpected broad or inherited ACL on restored SSH key:\n{stdout}"
        );
    }
}
