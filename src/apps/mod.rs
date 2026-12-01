pub mod catalog;
pub mod cli_verify;
pub mod discovery;
pub mod manifest;
pub mod restore;
pub mod safety;

pub use catalog::{
    curated_tested_scoop_names, download_scoop_package, load_curated_tested_scoop_catalog,
    parse_scoop_manifest_json, scoop_cache_index_path, search_scoop_catalog,
};
pub use cli_verify::{
    add_cli_dir_to_user_path_and_reverify, evaluate_cli_command, known_cli_specs_for_app,
    resolve_command_in_path_list, verify_cli_commands_for_app,
};
pub use discovery::{
    classify_winget_eligibility, list_installed_apps, list_registry_installed_apps,
    parse_winget_list_output, supports_custom_install_dir,
};
pub use manifest::{
    compare_apps_against_installed, load_app_backup_and_compare, parse_apps_backup_str,
    resolve_app_installer_checked, resolve_app_installer_path, save_apps_manifest_v2,
    verify_offline_installers,
};
pub use restore::restore_apps;
pub use safety::{
    compute_sha256, is_symlink_or_reparse_point, make_relative_path, parse_safe_relative_segments,
    path_is_within_case_insensitive, resolve_relative_to_manifest,
    verify_existing_path_inside_root,
};
