use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RuntimeMode {
    WinPe,
    BootedWindows,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub runtime_mode: RuntimeMode,
    pub is_winpe: bool,
    pub manufacturer: String,
    pub model: String,
    pub os_name: String,
    pub edition_id: String,
    pub display_version: String,
    pub build_number: String,
    pub ubr: u32,
    pub architecture: String,
    pub is_admin: bool,
    pub winget_available: bool,
    pub winget_version: Option<String>,
    pub user_profile: String,
    pub username: String,
    pub log_file_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserProfileInfo {
    pub username: String,
    pub profile_dir: String,
    pub ntuser_dat_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsPartitionInfo {
    pub drive_root: String,
    pub windows_dir: String,
    pub volume_label: String,
    pub os_name: String,
    pub display_version: String,
    pub build_number: String,
    pub architecture: String,
    pub computer_name: String,
    pub active_control_set: String,
    pub user_profiles: Vec<UserProfileInfo>,
    pub free_gb: f64,
    pub total_gb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageDriveInfo {
    pub drive_root: String,
    pub label: String,
    #[serde(default)]
    pub volume_serial: String,
    pub is_removable: bool,
    pub is_system_drive: bool,
    pub free_gb: f64,
    pub total_gb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecentUsbSelection {
    pub volume_serial: String,
    pub volume_label: String,
    pub relative_backup_subdir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RescueUsbCandidate {
    pub drive_root: String,
    pub label: String,
    pub volume_serial: String,
    pub is_removable: bool,
    pub free_gb: f64,
    pub total_gb: f64,
    pub has_backups_dir: bool,
    pub has_storage_f6_dir: bool,
    pub storage_f6_dir: Option<String>,
    pub sdio_exe_path: Option<String>,
    pub is_exe_drive: bool,
    pub matched_recent_serial: bool,
    pub matched_recent_label: bool,
    pub suggested_backup_dir: String,
    pub score: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteProbeResult {
    pub target_dir: String,
    pub writable: bool,
    pub likely_drive_protect: bool,
    pub reason: String,
    pub guidance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrvloadResult {
    pub inf_paths: Vec<String>,
    pub loaded_count: usize,
    pub failed_count: usize,
    pub messages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DismDriverItem {
    pub published_name: String,
    pub original_file_name: String,
    pub inbox: bool,
    pub class_name: String,
    pub provider_name: String,
    pub date: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DismBackupResult {
    pub target_image: String,
    pub output_dir: String,
    pub manifest_path: String,
    pub driver_count: usize,
    pub output_log: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DismInjectResult {
    pub target_image: String,
    pub source_dir: String,
    pub added_count: usize,
    pub failed_count: usize,
    pub output_log: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfflineHiveBackupResult {
    pub target_image: String,
    pub selected_username: String,
    pub active_control_set: String,
    pub output_dir: String,
    pub apps_manifest_path: Option<String>,
    pub apps_count: usize,
    pub path_backup_path: Option<String>,
    pub path_entries_count: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DriverDeviceItem {
    pub instance_id: String,
    pub device_name: String,
    pub class_name: String,
    pub class_guid: String,
    pub manufacturer: String,
    pub status: String,
    pub problem_code: Option<String>,
    pub problem_status: Option<String>,
    pub inf_name: String,
    pub original_inf_name: String,
    pub provider_name: String,
    pub driver_version: String,
    pub driver_date: String,
    pub signer_name: String,
    pub hardware_ids: Vec<String>,
    pub compatible_ids: Vec<String>,
    pub is_third_party: bool,
    pub is_network: bool,
    pub is_problem: bool,
    pub has_missing_driver: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DriverPackageGroup {
    Network,
    NonNetworkThirdParty,
    Unclassified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DriverBackupScope {
    NetworkOnly,
    ThirdPartyNonNetwork,
    AllThirdParty,
    SelectedOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum DriverExportStatus {
    #[default]
    Exported,
    Skipped,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DriverPackageEntry {
    pub published_inf: String,
    pub original_inf: String,
    pub display_name: String,
    pub class_name: String,
    pub class_guid: String,
    pub extension_id: String,
    pub provider_name: String,
    pub driver_version: String,
    pub driver_date: String,
    pub signer_name: String,
    pub group: DriverPackageGroup,
    pub attached_to_device: bool,
    pub is_virtual_or_addon: bool,
    pub is_problem: bool,
    pub attached_device_names: Vec<String>,
    pub hardware_ids: Vec<String>,
    pub instance_ids: Vec<String>,
    pub classification_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverScanSnapshot {
    pub devices: Vec<DriverDeviceItem>,
    pub store_packages: Vec<DriverPackageEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverExportPlan {
    pub scope: DriverBackupScope,
    pub output_dir: String,
    pub unique_inf_count: usize,
    pub packages: Vec<DriverPackageEntry>,
    pub pre_skipped: Vec<DriverExportItem>,
    pub unclassified_excluded_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverExportItem {
    pub inf_name: String,
    pub original_inf_name: String,
    pub device_names: Vec<String>,
    pub is_network: bool,
    pub success: bool,
    #[serde(default)]
    pub status: DriverExportStatus,
    #[serde(default)]
    pub group: Option<DriverPackageGroup>,
    #[serde(default)]
    pub attached_to_device: Option<bool>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverBackupResult {
    pub output_dir: String,
    pub manifest_path: String,
    pub exported_count: usize,
    #[serde(default)]
    pub skipped_count: usize,
    pub failed_count: usize,
    #[serde(default)]
    pub scope: Option<String>,
    pub items: Vec<DriverExportItem>,
    pub used_elevation: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverBackupManifest {
    pub schema_version: u32,
    pub created_at: String,
    pub mode: String,
    pub system_manufacturer: String,
    pub system_model: String,
    pub os_summary: String,
    pub architecture: String,
    pub exported_infs: Vec<DriverExportItem>,
    pub devices_snapshot: Vec<DriverDeviceItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverRestoreItemResult {
    pub inf_path: String,
    pub file_name: String,
    pub added_to_store: bool,
    pub already_exists: bool,
    pub installed: bool,
    pub reboot_required: bool,
    pub exit_code: i32,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverRestoreResult {
    pub source_folder: String,
    pub total_inf: usize,
    pub store_added_count: usize,
    pub store_already_present_count: usize,
    pub store_failed_count: usize,
    pub reboot_required: bool,
    pub rescan_performed: bool,
    pub rescan_message: String,
    pub devices_before_problem: usize,
    pub devices_after_problem: usize,
    pub resolved_devices: Vec<String>,
    pub remaining_problem_devices: Vec<DriverDeviceItem>,
    pub items: Vec<DriverRestoreItemResult>,
    pub used_elevation: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VendorLookupHint {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkReportResult {
    pub txt_path: String,
    pub json_path: String,
    pub device_count: usize,
    pub problem_count: usize,
    pub devices: Vec<DriverDeviceItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CompareStatus {
    Installed,
    NotInstalled,
    VersionMismatch,
    Unverified,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEntry {
    pub name: String,
    pub id: String,
    pub version: String,
    pub installed_version: String,
    pub available_version: String,
    pub source: String,
    pub manifest_status: String,
    pub compare_status: CompareStatus,
    pub catalog_supported: bool,
    pub ineligible_reason: Option<String>,
    pub installer_type: Option<String>,
    pub supports_custom_install_dir: bool,
    pub installer_rel_path: Option<String>,
    pub installer_abs_path: Option<String>,
    pub installer_sha256: Option<String>,
    pub installer_url: Option<String>,
    pub download_status: Option<String>,
    pub download_reason: Option<String>,
    pub cli_commands: Vec<String>,
    pub extract_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppManifestV2 {
    pub schema_version: u32,
    pub created_at: String,
    pub source_machine: String,
    pub scopes_note: String,
    pub apps: Vec<AppEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppLoadBackupResult {
    pub manifest_path: String,
    pub format_detected: String,
    pub winget_available: bool,
    pub notice: Option<String>,
    pub apps: Vec<AppEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoopSearchEntry {
    pub name: String,
    pub bucket: String,
    pub version: String,
    pub description: String,
    pub homepage: String,
    pub license: String,
    pub architecture: String,
    pub url: Option<String>,
    pub hash: Option<String>,
    pub installer_type: String,
    pub supports_custom_install_dir: bool,
    pub bin_commands: Vec<String>,
    pub extract_dir: Option<String>,
    pub has_scripts: bool,
    pub depends: Vec<String>,
    pub tested_supported: bool,
    pub manual_only: bool,
    pub support_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDownloadItemResult {
    pub app_id: String,
    pub app_name: String,
    pub success: bool,
    pub relative_path: Option<String>,
    pub absolute_path: Option<String>,
    pub sha256: Option<String>,
    pub installer_type: Option<String>,
    pub supports_custom_install_dir: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDownloadSummary {
    pub save_dir: String,
    pub manifest_path: Option<String>,
    pub downloaded_count: usize,
    pub skipped_count: usize,
    pub failed_count: usize,
    pub items: Vec<AppDownloadItemResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum IntegrityState {
    Verified,
    NoReferenceHash,
    Mismatch,
    MissingFile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallerIntegrityCheck {
    pub app_id: String,
    pub app_name: String,
    pub file_path: String,
    pub exists: bool,
    pub expected_sha256: Option<String>,
    pub actual_sha256: Option<String>,
    pub integrity_state: IntegrityState,
    pub installer_type: Option<String>,
    pub supports_custom_install_dir: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CliPathStatus {
    Ok,
    MissingFromPath,
    PointingToOldLocation,
    NotDetected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliPathCheckItem {
    pub app_id: String,
    pub app_name: String,
    pub command: String,
    pub found_in_path: bool,
    pub resolved_path: Option<String>,
    pub verified_exe_path: Option<String>,
    pub verified_bin_dir: Option<String>,
    pub status: CliPathStatus,
    pub needs_user_path_update: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInstallRequestItem {
    pub app: AppEntry,
    pub install_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInstallItemResult {
    pub app_id: String,
    pub app_name: String,
    pub method: String,
    pub success: bool,
    pub exit_code: i32,
    pub message: String,
    pub post_status: CompareStatus,
    pub cli_checks: Vec<CliPathCheckItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppRestoreSummary {
    pub installed_count: usize,
    pub failed_count: usize,
    pub skipped_count: usize,
    pub items: Vec<AppInstallItemResult>,
    pub rescanned_apps: Vec<AppEntry>,
    pub cli_checks: Vec<CliPathCheckItem>,
}

// ==================== APP DATA & DOCUMENTS ====================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum AppDataCategory {
    AppConfig,
    ReferenceDoc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDataSourceCandidate {
    pub id: String,
    pub preset_key: String,
    pub name: String,
    pub category: AppDataCategory,
    pub is_dir: bool,
    pub source_path: String,
    pub target_rel_to_profile: String,
    pub exists: bool,
    #[serde(default)]
    pub size_bytes: Option<u64>,
    #[serde(default)]
    pub file_count: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDataBackupFailure {
    pub id: String,
    pub name: String,
    pub source_path: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDataManifestItem {
    pub id: String,
    pub preset_key: String,
    pub name: String,
    pub category: AppDataCategory,
    pub is_dir: bool,
    pub rel_backup_path: String,
    pub target_rel_to_profile: String,
    pub original_source_path: String,
    pub file_count: usize,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDataManifest {
    pub schema_version: u32,
    pub created_at: String,
    pub source_username: String,
    pub source_partition: String,
    pub excluded_note: String,
    pub items: Vec<AppDataManifestItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDataBackupResult {
    pub output_dir: String,
    pub manifest_path: String,
    pub copied_items: usize,
    #[serde(default)]
    pub failed_count: usize,
    #[serde(default)]
    pub partial_success: bool,
    pub total_files: usize,
    pub total_bytes: u64,
    pub skipped_messages: Vec<String>,
    #[serde(default)]
    pub failed_items: Vec<AppDataBackupFailure>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDataRestorePreviewItem {
    pub item: AppDataManifestItem,
    #[serde(default)]
    pub backup_root_dir: String,
    #[serde(default)]
    pub target_profile_root: String,
    pub backup_abs_path: String,
    pub backup_exists: bool,
    pub target_dest_path: String,
    pub target_already_exists: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDataRestoreResult {
    pub restored_count: usize,
    pub failed_count: usize,
    pub backup_created_count: usize,
    pub messages: Vec<String>,
}

// ==================== PATH ====================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PathScope {
    User,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathScopeSnapshot {
    pub scope: PathScope,
    pub raw_value: String,
    pub reg_type: String,
    pub entries: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathBackupSnapshot {
    pub schema_version: u32,
    pub created_at: String,
    pub source_username: String,
    pub source_user_profile: String,
    pub user_path: PathScopeSnapshot,
    pub system_path: PathScopeSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PathPreviewStatus {
    AlreadyPresent,
    MissingDir,
    NeedsRemap,
    ReadyToAdd,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathPreviewItem {
    pub index: usize,
    pub raw_entry: String,
    pub expanded_entry: String,
    pub suggested_entry: Option<String>,
    pub status: PathPreviewStatus,
    pub selected_by_default: bool,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathPreviewResult {
    pub scope: PathScope,
    pub current_raw_value: String,
    pub current_reg_type: String,
    pub current_entries: Vec<String>,
    pub items: Vec<PathPreviewItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathWriteResult {
    pub scope: PathScope,
    pub added_count: usize,
    pub final_raw_value: String,
    pub final_entries: Vec<String>,
    pub reg_type: String,
    pub undo_snapshot_path: String,
    pub broadcast_sent: bool,
    pub used_elevation: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FastRestoreBundleManifest {
    pub schema_version: u32,
    pub created_at: String,
    pub system_info: SystemInfo,
    pub drivers_rel_dir: Option<String>,
    pub network_rescue_rel_dir: Option<String>,
    pub apps_manifest_rel_path: Option<String>,
    #[serde(default)]
    pub app_installers_count: usize,
    pub app_data_manifest_rel_path: Option<String>,
    pub path_backup_rel_path: Option<String>,
    pub hardware_report_rel_path: Option<String>,
    #[serde(default)]
    pub secrets_vault_rel_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleInspectResult {
    pub bundle_dir: String,
    pub format_detected: String,
    pub manifest: Option<FastRestoreBundleManifest>,
    pub drivers_dir: Option<String>,
    pub driver_inf_count: usize,
    pub network_rescue_dir: Option<String>,
    pub network_inf_count: usize,
    pub apps_manifest_path: Option<String>,
    pub apps_count: usize,
    #[serde(default)]
    pub app_installers_count: usize,
    pub app_data_manifest_path: Option<String>,
    pub app_data_count: usize,
    pub path_backup_path: Option<String>,
    pub path_entries_count: usize,
    pub hardware_report_path: Option<String>,
    #[serde(default)]
    pub secrets_vault_path: Option<String>,
}

// ==================== ENCRYPTED SECRETS VAULT (Wi-Fi & SSH) ====================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WifiProfileCandidate {
    pub profile_name: String,
    pub interface_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SshFileCandidate {
    pub file_name: String,
    pub full_path: String,
    pub rel_path: String,
    pub size_bytes: u64,
    pub is_private_key: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VaultKdfParams {
    pub algorithm: String,
    pub version: u32,
    pub memory_kib: u32,
    pub iterations: u32,
    pub parallelism: u32,
    pub salt_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VaultCipherInfo {
    pub algorithm: String,
    pub nonce_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VaultPublicMeta {
    pub created_at: String,
    pub wifi_count: usize,
    pub ssh_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EncryptedVaultEnvelope {
    pub format: String,
    pub schema_version: u32,
    pub kdf: VaultKdfParams,
    pub cipher: VaultCipherInfo,
    pub summary_meta: VaultPublicMeta,
    pub ciphertext_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, zeroize::Zeroize, zeroize::ZeroizeOnDrop)]
#[serde(rename_all = "camelCase")]
pub struct WifiVaultEntry {
    pub profile_name: String,
    pub interface_name: String,
    pub xml_content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, zeroize::Zeroize, zeroize::ZeroizeOnDrop)]
#[serde(rename_all = "camelCase")]
pub struct SshVaultEntry {
    pub file_name: String,
    pub rel_path: String,
    pub content_hex: String,
    pub is_private_key: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, zeroize::Zeroize, zeroize::ZeroizeOnDrop)]
#[serde(rename_all = "camelCase")]
pub struct VaultPayload {
    pub created_at: String,
    pub wifi_profiles: Vec<WifiVaultEntry>,
    pub ssh_files: Vec<SshVaultEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultCreateResult {
    pub vault_path: String,
    pub wifi_count: usize,
    pub ssh_count: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultRestoreResult {
    pub wifi_total: usize,
    pub ssh_total: usize,
    pub ssh_restored: usize,
    pub wifi_imported: usize,
    pub decrypted_wifi_names: Vec<String>,
    pub decrypted_ssh_files: Vec<String>,
    pub messages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ElevatedJob {
    ExportDrivers {
        inf_names: Vec<String>,
        output_dir: String,
        mode: String,
    },
    RestoreDrivers {
        folder_path: String,
    },
    WriteSystemPath {
        entries: Vec<String>,
        undo_dir: String,
        confirmed_system_write: bool,
        preferred_reg_type: Option<String>,
    },
    DismBackup {
        target_root: String,
        output_dir: String,
    },
    DismInject {
        target_root: String,
        source_dir: String,
    },
    OfflineHiveBackup {
        target_root: String,
        selected_username: String,
        output_dir: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElevatedJobResult {
    pub ok: bool,
    pub error: Option<String>,
    pub payload_json: Option<String>,
}
