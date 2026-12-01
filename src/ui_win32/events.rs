use super::*;

impl AppUiState {
    pub unsafe fn apply_preview_scenario(&mut self, name: &str) {
        match name {
            "no-backup" => {
                self.force_winpe_view = false;
                self.ov_view = OverviewView::OpenedBackup;
                self.bundle_inspect = None;
                self.render_opened_backup();
                self.set_status(
                    StatusTone::Info,
                    self.tr(
                        "Chưa mở bản sao lưu nào — bấm 'Chọn bản khác...' để chọn thư mục trên USB.",
                        "No backup opened yet — click 'Open Another...' to select a folder on USB.",
                    ),
                    Some(0),
                    None,
                );
            }
            "backup-step1" => {
                self.force_winpe_view = false;
                self.ov_view = OverviewView::BackupStep1;
                self.refresh_overview_dynamic_text();
            }
            "backup-step2" => {
                self.force_winpe_view = false;
                self.ov_view = OverviewView::BackupStep2;
                self.refresh_overview_dynamic_text();
            }
            "backup-step3" => {
                self.force_winpe_view = false;
                self.ov_view = OverviewView::BackupStep3;
                self.backup_dest_dir = r"E:\FastRestore_USB".to_string();
                set_text(self.ov_wz_edit_dest, &self.backup_dest_dir);
                self.refresh_overview_dynamic_text();
            }
            "backing-up" => {
                self.force_winpe_view = false;
                self.ov_view = OverviewView::BackupStep3;
                self.backup_dest_dir = r"E:\FastRestore_USB".to_string();
                set_text(self.ov_wz_edit_dest, &self.backup_dest_dir);
                self.refresh_overview_dynamic_text();
                self.set_status(
                    StatusTone::Info,
                    self.tr(
                        "Đang sao lưu Driver và Dữ liệu ứng dụng ra E:\\FastRestore_USB...",
                        "Backing up Drivers and App Data to E:\\FastRestore_USB...",
                    ),
                    Some(58),
                    None,
                );
            }
            "backup-loaded" => {
                self.force_winpe_view = false;
                self.ov_view = OverviewView::OpenedBackup;
                self.bundle_inspect = Some(BundleInspectResult {
                    bundle_dir: r"E:\FastRestore_Backup_20261128".to_string(),
                    format_detected: "fastrestore_v2_bundle".to_string(),
                    manifest: None,
                    drivers_dir: Some(r"E:\FastRestore_Backup_20261128\drivers".to_string()),
                    driver_inf_count: 18,
                    network_rescue_dir: Some(
                        r"E:\FastRestore_Backup_20261128\network-rescue".to_string(),
                    ),
                    network_inf_count: 4,
                    apps_manifest_path: Some(
                        r"E:\FastRestore_Backup_20261128\apps-manifest.json".to_string(),
                    ),
                    apps_count: 26,
                    app_installers_count: 4,
                    app_data_manifest_path: Some(
                        r"E:\FastRestore_Backup_20261128\app-data\app-data-manifest.json"
                            .to_string(),
                    ),
                    app_data_count: 5,
                    path_backup_path: Some(
                        r"E:\FastRestore_Backup_20261128\path-backup.json".to_string(),
                    ),
                    path_entries_count: 14,
                    hardware_report_path: Some(
                        r"E:\FastRestore_Backup_20261128\network-rescue\network-rescue-report.txt"
                            .to_string(),
                    ),
                    secrets_vault_path: Some(
                        r"E:\FastRestore_Backup_20261128\fastrestore-secrets.frvault".to_string(),
                    ),
                });
                self.render_opened_backup();
                self.set_status(
                    StatusTone::Ready,
                    self.tr(
                        "Đã mở bản sao lưu trên USB (18 driver, 26 app danh sách / 4 bộ cài offline, 5 mục dữ liệu). Hãy chọn phần cần khôi phục.",
                        "Backup opened on USB (18 drivers, 26 apps listed / 4 offline installers, 5 app-data items). Choose items to restore.",
                    ),
                    Some(100),
                    None,
                );
            }
            "no-windows-drive" => {
                self.force_winpe_view = true;
                combo_set_sel(self.combo_mode, 1);
                self.partitions.clear();
                self.render_partitions();
                self.set_status(
                    StatusTone::Warn,
                    self.tr(
                        "Chưa tìm thấy bản Windows nào. Hãy nạp driver ổ đĩa (NVMe/VMD) hoặc bấm 'Quét lại ổ đĩa'.",
                        "No Windows drive found. Load storage driver (.inf) or click 'Scan Drives Again'.",
                    ),
                    Some(0),
                    Some(RetryAction::ScanDrives),
                );
            }
            "winpe-ready" => {
                self.force_winpe_view = true;
                combo_set_sel(self.combo_mode, 1);
                self.partitions = vec![WindowsPartitionInfo {
                    drive_root: "D:\\".to_string(),
                    windows_dir: "D:\\Windows".to_string(),
                    volume_label: "WindowsOS".to_string(),
                    os_name: "Windows 11 Pro".to_string(),
                    display_version: "24H2".to_string(),
                    build_number: "26100".to_string(),
                    architecture: "x64".to_string(),
                    computer_name: "WORKSTATION".to_string(),
                    active_control_set: "ControlSet001".to_string(),
                    user_profiles: vec![
                        UserProfileInfo {
                            username: "Alice".to_string(),
                            profile_dir: "D:\\Users\\Alice".to_string(),
                            ntuser_dat_path: "D:\\Users\\Alice\\NTUSER.DAT".to_string(),
                        },
                        UserProfileInfo {
                            username: "Admin".to_string(),
                            profile_dir: "D:\\Users\\Admin".to_string(),
                            ntuser_dat_path: "D:\\Users\\Admin\\NTUSER.DAT".to_string(),
                        },
                    ],
                    free_gb: 118.4,
                    total_gb: 476.0,
                }];
                self.storage_drives = vec![
                    StorageDriveInfo {
                        drive_root: "E:\\".to_string(),
                        label: "RESCUE_USB".to_string(),
                        volume_serial: "A1B2C3D4".to_string(),
                        is_removable: true,
                        is_system_drive: false,
                        free_gb: 24.8,
                        total_gb: 28.9,
                    },
                    StorageDriveInfo {
                        drive_root: "D:\\".to_string(),
                        label: "WindowsOS".to_string(),
                        volume_serial: "B2C3D4E5".to_string(),
                        is_removable: false,
                        is_system_drive: true,
                        free_gb: 118.4,
                        total_gb: 476.0,
                    },
                ];
                self.winpe_usb_dir = "E:\\FastRestore_USB".to_string();
                self.render_storage_combos();
                self.render_partitions();
                self.set_status(
                    StatusTone::Ready,
                    self.tr(
                        "Chế độ WinPE sẵn sàng: Đã xác định Windows nguồn D:\\ (Alice) và USB đích E:\\.",
                        "WinPE ready: Target Windows D:\\ (Alice) and USB destination E:\\ detected.",
                    ),
                    Some(0),
                    None,
                );
            }
            "offline" => {
                self.set_status(
                    StatusTone::Warn,
                    self.tr(
                        "Đang mất kết nối Internet: Không tải được gói trực tuyến. Bạn vẫn sao lưu, cài driver & cài bộ cài đã lưu trên USB bình thường — hoặc kết nối mạng rồi bấm Thử lại.",
                        "Offline: Cannot reach online catalog. You can still back up, restore drivers, and install offline USB packages — or connect and Retry.",
                    ),
                    Some(0),
                    Some(RetryAction::SearchScoop("ripgrep".to_string())),
                );
                set_text(
                    self.app_detail,
                    self.tr(
                        "Trạng thái mất mạng: Kho gói trực tuyến (Scoop) cần Internet.\r\nGiải pháp: Chuyển sang chọn bộ cài đã tải sẵn trên USB trong danh sách trên, hoặc cắm dây mạng/nạp driver LAN rồi bấm 'Thử lại'.",
                        "Offline mode: Scoop catalog requires Internet.\r\nNext step: Install saved offline packages from USB above, or connect LAN/Wi-Fi and click Retry.",
                    ),
                );
            }
            "error" => {
                self.log_expanded = true;
                let btn_txt = self.tr("Ẩn chi tiết (-)", "Hide details (-)").to_string();
                self.set_btn_text(IDC_FOOTER_BTN_TOGGLE, self.footer_btn_toggle, &btn_txt);
                self.append_log_line("2026-11-28 18:55:00 [ERROR] DISM /Export-Driver exited with code 5: Access is denied.");
                self.set_status(
                    StatusTone::Error,
                    self.tr(
                        "Không xuất được driver do thiếu quyền hoặc ổ đích chỉ đọc. Hãy chạy quyền quản trị / kiểm tra USB rồi bấm Thử lại.",
                        "Driver backup failed (access denied or read-only USB). Run as Admin or check USB permissions, then click Retry.",
                    ),
                    Some(0),
                    Some(RetryAction::ScanDrivers),
                );
            }
            "driver-cases" => {
                self.force_winpe_view = false;
                self.drivers = vec![
                    DriverDeviceItem {
                        instance_id:
                            r"PCI\VEN_10EC&DEV_8168&SUBSYS_86771043&REV_15\4&1A2B3C&0&00E4"
                                .to_string(),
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
                        signer_name: "Microsoft Windows Hardware Compatibility Publisher"
                            .to_string(),
                        hardware_ids: vec![r"PCI\VEN_10EC&DEV_8168&REV_15".to_string()],
                        compatible_ids: vec![r"PCI\VEN_10EC&DEV_8168".to_string()],
                        is_third_party: true,
                        is_network: true,
                        is_problem: false,
                        has_missing_driver: false,
                    },
                    DriverDeviceItem {
                        instance_id:
                            r"PCI\VEN_8086&DEV_06F0&SUBSYS_00748086&REV_00\3&11583659&0&A3"
                                .to_string(),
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
                        signer_name: "Microsoft Windows Hardware Compatibility Publisher"
                            .to_string(),
                        hardware_ids: vec![r"PCI\VEN_8086&DEV_06F0&SUBSYS_00748086".to_string()],
                        compatible_ids: vec![r"PCI\VEN_8086&DEV_06F0".to_string()],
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
                    DriverDeviceItem {
                        instance_id: r"PCI\VEN_10EC&DEV_5229&REV_01\4&20F12A&0&00E1".to_string(),
                        device_name: "Realtek PCIe CardReader".to_string(),
                        class_name: "Unknown".to_string(),
                        class_guid: "{4d36e97e-e325-11ce-bfc1-08002be10318}".to_string(),
                        manufacturer: "Realtek".to_string(),
                        status: "Problem (Code 28)".to_string(),
                        problem_code: Some("28".to_string()),
                        problem_status: Some(
                            "The drivers for this device are not installed.".to_string(),
                        ),
                        inf_name: String::new(),
                        original_inf_name: String::new(),
                        provider_name: String::new(),
                        driver_version: String::new(),
                        driver_date: String::new(),
                        signer_name: String::new(),
                        hardware_ids: vec![r"PCI\VEN_10EC&DEV_5229&REV_01".to_string()],
                        compatible_ids: Vec::new(),
                        is_third_party: false,
                        is_network: false,
                        is_problem: true,
                        has_missing_driver: true,
                    },
                ];
                self.driver_packages = vec![
                    DriverPackageEntry {
                        published_inf: "oem148.inf".to_string(),
                        original_inf: "rt640x64.inf".to_string(),
                        display_name: "Realtek PCIe GbE Family Controller".to_string(),
                        class_name: "Net".to_string(),
                        class_guid: "{4d36e972-e325-11ce-bfc1-08002be10318}".to_string(),
                        extension_id: String::new(),
                        provider_name: "Realtek".to_string(),
                        driver_version: "1125.10.720.2022".to_string(),
                        driver_date: "07/20/2022".to_string(),
                        signer_name: "Microsoft Windows Hardware Compatibility Publisher"
                            .to_string(),
                        group: DriverPackageGroup::Network,
                        attached_to_device: true,
                        is_virtual_or_addon: false,
                        is_problem: false,
                        attached_device_names: vec![
                            "Realtek PCIe GbE Family Controller".to_string()
                        ],
                        hardware_ids: vec![r"PCI\VEN_10EC&DEV_8168&REV_15".to_string()],
                        instance_ids: vec![
                            r"PCI\VEN_10EC&DEV_8168&SUBSYS_86771043&REV_15\4&1A2B3C&0&00E4"
                                .to_string(),
                        ],
                        classification_reason: "Gắn với thiết bị mạng LAN (Net)".to_string(),
                    },
                    DriverPackageEntry {
                        published_inf: "oem164.inf".to_string(),
                        original_inf: "netwtw10.inf".to_string(),
                        display_name: "Intel(R) Wi-Fi 6 AX201 160MHz".to_string(),
                        class_name: "Net".to_string(),
                        class_guid: "{4d36e972-e325-11ce-bfc1-08002be10318}".to_string(),
                        extension_id: String::new(),
                        provider_name: "Intel".to_string(),
                        driver_version: "22.220.0.4".to_string(),
                        driver_date: "03/28/2023".to_string(),
                        signer_name: "Microsoft Windows Hardware Compatibility Publisher"
                            .to_string(),
                        group: DriverPackageGroup::Network,
                        attached_to_device: true,
                        is_virtual_or_addon: false,
                        is_problem: false,
                        attached_device_names: vec!["Intel(R) Wi-Fi 6 AX201 160MHz".to_string()],
                        hardware_ids: vec![r"PCI\VEN_8086&DEV_06F0&SUBSYS_00748086".to_string()],
                        instance_ids: vec![
                            r"PCI\VEN_8086&DEV_06F0&SUBSYS_00748086&REV_00\3&11583659&0&A3"
                                .to_string(),
                        ],
                        classification_reason: "Gắn với bộ điều hợp Wi-Fi (Net)".to_string(),
                    },
                    DriverPackageEntry {
                        published_inf: "oem130.inf".to_string(),
                        original_inf: "vbaudio_cable64_win7.inf".to_string(),
                        display_name: "VB-Audio Virtual Cable".to_string(),
                        class_name: "MEDIA".to_string(),
                        class_guid: "{4d36e96c-e325-11ce-bfc1-08002be10318}".to_string(),
                        extension_id: String::new(),
                        provider_name: "VB-Audio Software".to_string(),
                        driver_version: "1.0.3.5".to_string(),
                        driver_date: "12/08/2014".to_string(),
                        signer_name: "VB-Audio Software".to_string(),
                        group: DriverPackageGroup::NonNetworkThirdParty,
                        attached_to_device: true,
                        is_virtual_or_addon: true,
                        is_problem: false,
                        attached_device_names: vec!["VB-Audio Virtual Cable".to_string()],
                        hardware_ids: vec!["VBAudioVACWDM".to_string()],
                        instance_ids: vec![r"ROOT\MEDIA\0001".to_string()],
                        classification_reason: "Driver ảo/bổ sung ngoài mạng (ROOT\\MEDIA — VB-Audio Virtual Cable)".to_string(),
                    },
                    DriverPackageEntry {
                        published_inf: "oem199.inf".to_string(),
                        original_inf: "dax_ext_detached.inf".to_string(),
                        display_name: "dax_ext_detached.inf (oem199.inf)".to_string(),
                        class_name: "Extension".to_string(),
                        class_guid: "{e2f84ce7-8efa-411c-aa69-97454ca4cb57}".to_string(),
                        extension_id: "{11112222-3333-4444-5555-666677778888}".to_string(),
                        provider_name: "Dolby".to_string(),
                        driver_version: "3.30201.200.0".to_string(),
                        driver_date: "05/12/2023".to_string(),
                        signer_name: "Microsoft Windows Hardware Compatibility Publisher"
                            .to_string(),
                        group: DriverPackageGroup::Unclassified,
                        attached_to_device: false,
                        is_virtual_or_addon: false,
                        is_problem: false,
                        attached_device_names: Vec::new(),
                        hardware_ids: Vec::new(),
                        instance_ids: Vec::new(),
                        classification_reason: "Gói Driver Store chưa gắn thiết bị (Extension) — chỉ xuất khi chọn 'Tất cả driver bên thứ ba' hoặc tự tích chọn".to_string(),
                    },
                ];
                self.rebuild_driver_rows();
                self.selected_driver_infs = self
                    .driver_rows
                    .iter()
                    .filter(|r| {
                        r.is_third_party
                            && !r.published_inf.is_empty()
                            && r.group != Some(DriverPackageGroup::Unclassified)
                    })
                    .map(|r| r.published_inf.to_ascii_lowercase())
                    .collect();
                self.render_drivers();
                self.set_status(
                    StatusTone::Ready,
                    self.tr(
                        "Mẫu Driver Store: LAN/Wi-Fi, VB-Audio Virtual Cable (ảo ngoài mạng), gói chưa gắn thiết bị & thiếu driver.",
                        "Driver Store cases: LAN/Wi-Fi, VB-Audio Virtual Cable (virtual non-network), detached INF & missing driver.",
                    ),
                    Some(100),
                    None,
                );
            }
            "vault-30" => {
                self.force_winpe_view = false;
                self.ov_view = OverviewView::BackupStep2;
                let mut sample_w = Vec::with_capacity(35);
                for idx in 1..=35 {
                    sample_w.push(WifiProfileCandidate {
                        profile_name: format!("Office-Corp-WiFi-{idx:02}"),
                        interface_name: if idx % 2 == 0 {
                            "Wi-Fi".to_string()
                        } else {
                            "Wi-Fi 2".to_string()
                        },
                    });
                }
                let sample_s = vec![
                    SshFileCandidate {
                        file_name: "id_ed25519".to_string(),
                        full_path: r"C:\Users\Demo\.ssh\id_ed25519".to_string(),
                        rel_path: ".ssh/id_ed25519".to_string(),
                        size_bytes: 464,
                        is_private_key: true,
                    },
                    SshFileCandidate {
                        file_name: "id_rsa".to_string(),
                        full_path: r"C:\Users\Demo\.ssh\id_rsa".to_string(),
                        rel_path: ".ssh/id_rsa".to_string(),
                        size_bytes: 2602,
                        is_private_key: true,
                    },
                    SshFileCandidate {
                        file_name: "config".to_string(),
                        full_path: r"C:\Users\Demo\.ssh\config".to_string(),
                        rel_path: ".ssh/config".to_string(),
                        size_bytes: 512,
                        is_private_key: false,
                    },
                    SshFileCandidate {
                        file_name: "known_hosts".to_string(),
                        full_path: r"C:\Users\Demo\.ssh\known_hosts".to_string(),
                        rel_path: ".ssh/known_hosts".to_string(),
                        size_bytes: 1840,
                        is_private_key: false,
                    },
                ];
                self.sample_wifi_profiles = Some(sample_w);
                self.sample_ssh_files = Some(sample_s);
                self.refresh_overview_dynamic_text();
                self.set_status(
                    StatusTone::Ready,
                    self.tr(
                        "Mẫu 35 hồ sơ Wi-Fi + 4 tệp SSH sẵn sàng để kiểm thử cấu hình gói mã hóa.",
                        "35 sample Wi-Fi profiles + 4 SSH files ready for Vault dialog testing.",
                    ),
                    Some(100),
                    None,
                );
            }
            _ => {}
        }
        self.refresh_sys_banner();
        self.show_active_tab();
        self.layout();
    }

    pub unsafe fn handle_worker_events(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                WorkerEvent::Log(line) => self.append_log_line(&line),
                WorkerEvent::Progress(pct, msg) => {
                    self.set_status(StatusTone::Info, &msg, Some(pct), None);
                }
                WorkerEvent::Error(err, retry) => {
                    let friendly = format!("{err} Hãy kiểm tra lại rồi bấm Thử lại.");
                    self.append_log_line(&format!("[ERROR] {err}"));
                    self.set_status(StatusTone::Error, &friendly, Some(0), retry);
                    msg_err(self.hwnd, "FastRestore", &err);
                }
                WorkerEvent::SystemLoaded(sys) => {
                    if sys.is_winpe {
                        self.force_winpe_view = true;
                        combo_set_sel(self.combo_mode, 1);
                    }
                    self.system_info = Some(sys);
                    self.refresh_sys_banner();
                    self.show_active_tab();
                    self.layout();
                }
                WorkerEvent::DrivesLoaded(parts, drives) => {
                    self.partitions = parts;
                    self.storage_drives = drives;
                    self.render_storage_combos();
                    self.render_partitions();
                    self.show_active_tab();
                    self.layout();
                    let msg = if self.partitions.is_empty() && self.is_winpe_view() {
                        self.tr(
                            "Chưa thấy phân vùng Windows. Nếu dùng ổ NVMe/VMD, hãy bấm 'Nạp driver ổ đĩa' rồi quét lại.",
                            "No Windows partition found. Load NVMe/VMD storage driver then scan again.",
                        )
                        .to_string()
                    } else {
                        format!(
                            "{}: {} Windows, {} USB/ổ đĩa.",
                            self.tr("Đã quét xong ổ đĩa", "Scanned drives"),
                            self.partitions.len(),
                            self.storage_drives.len()
                        )
                    };
                    let tone = if self.partitions.is_empty() && self.is_winpe_view() {
                        StatusTone::Warn
                    } else {
                        StatusTone::Ready
                    };
                    self.set_status(tone, &msg, Some(0), None);
                }
                WorkerEvent::DrvloadDone(msg) => {
                    set_text(self.ov_pe_help, &msg);
                    self.set_status(
                        StatusTone::Ready,
                        "Đã nạp driver vào phiên cứu hộ (Drvload).",
                        Some(100),
                        None,
                    );
                    msg_info(self.hwnd, "Nạp driver cho phiên cứu hộ", &msg);
                }
                WorkerEvent::DismDone(msg) => {
                    set_text(self.ov_pe_help, &msg);
                    self.set_status(
                        StatusTone::Ready,
                        "Thao tác driver DISM hoàn tất.",
                        Some(100),
                        None,
                    );
                    msg_info(self.hwnd, "DISM Driver", &msg);
                }
                WorkerEvent::OfflineHivesDone(msg) => {
                    set_text(self.ov_pe_help, &msg);
                    self.set_status(
                        StatusTone::Ready,
                        "Đã xuất danh sách app, cấu hình & PATH về USB.",
                        Some(100),
                        None,
                    );
                    msg_info(self.hwnd, "Xuất dữ liệu từ bản Windows", &msg);
                }
                WorkerEvent::BundleCreated(dir, msg, partial) => {
                    self.set_output_dir(dir);
                    if self.ov_view == OverviewView::BackupStep3 {
                        set_text(self.ov_wz_review_edit, &msg);
                    }
                    if partial {
                        self.set_status(
                            StatusTone::Warn,
                            "Sao lưu hoàn tất một phần — xem chi tiết mục lỗi.",
                            Some(100),
                            None,
                        );
                    } else {
                        self.set_status(
                            StatusTone::Ready,
                            "Tạo bản sao lưu hoàn tất.",
                            Some(100),
                            None,
                        );
                    }
                    msg_info(self.hwnd, "FastRestore", &msg);
                }
                WorkerEvent::BundleInspected(info) => {
                    self.bundle_inspect = Some(*info);
                    self.ov_view = OverviewView::OpenedBackup;
                    self.render_opened_backup();
                    self.show_active_tab();
                    self.layout();
                    self.set_status(
                        StatusTone::Ready,
                        "Đã mở và kiểm tra nội dung bản sao lưu.",
                        Some(100),
                        None,
                    );
                }
                WorkerEvent::DriversLoaded(snap) => {
                    let was_empty = self.driver_packages.is_empty();
                    let dev_cnt = snap.devices.len();
                    let store_cnt = snap.store_packages.len();
                    let unclassified_cnt = snap
                        .store_packages
                        .iter()
                        .filter(|p| p.group == DriverPackageGroup::Unclassified)
                        .count();
                    self.drivers = snap.devices;
                    self.driver_packages = snap.store_packages;
                    if was_empty {
                        self.selected_driver_infs = self
                            .driver_packages
                            .iter()
                            .filter(|p| {
                                !p.published_inf.is_empty()
                                    && p.group != DriverPackageGroup::Unclassified
                            })
                            .map(|p| p.published_inf.to_ascii_lowercase())
                            .collect();
                    } else {
                        let valid: HashSet<String> = self
                            .driver_packages
                            .iter()
                            .filter(|p| !p.published_inf.is_empty())
                            .map(|p| p.published_inf.to_ascii_lowercase())
                            .collect();
                        self.selected_driver_infs.retain(|k| valid.contains(k));
                    }
                    self.render_drivers();
                    let msg = if self.lang == Lang::Vi {
                        format!(
                            "Đã quét {} thiết bị và {} gói Driver Store ({} gói chưa rõ nhóm).",
                            dev_cnt, store_cnt, unclassified_cnt
                        )
                    } else {
                        format!(
                            "Scanned {} devices and {} Driver Store packages ({} unclassified).",
                            dev_cnt, store_cnt, unclassified_cnt
                        )
                    };
                    self.set_status(StatusTone::Ready, &msg, Some(100), None);
                }
                WorkerEvent::DriverActionDone(msg, out_dir) => {
                    if let Some(d) = out_dir {
                        self.set_output_dir(d);
                    }
                    set_text(self.drv_detail, &msg);
                    self.set_status(
                        StatusTone::Ready,
                        "Thao tác driver hoàn tất.",
                        Some(100),
                        None,
                    );
                    msg_info(self.hwnd, "Driver", &msg);
                }
                WorkerEvent::AppsLoaded(apps, mpath, notice) => {
                    self.apps = apps;
                    if let Some(mp) = mpath {
                        let dir = Path::new(&mp)
                            .parent()
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_default();
                        self.app_download_dir = dir.clone();
                        set_text(self.app_lbl_dl_dir, &format!("Thư mục bộ cài: {dir}"));
                        self.apps_manifest_path = Some(mp);
                        self.selected_app_ids = self
                            .apps
                            .iter()
                            .filter(|a| {
                                a.compare_status == CompareStatus::NotInstalled
                                    || a.compare_status == CompareStatus::VersionMismatch
                            })
                            .map(|a| a.id.clone())
                            .collect();
                    }
                    if let Some(n) = notice {
                        set_text(self.app_detail, &n);
                    }
                    self.render_apps();
                    self.set_status(
                        StatusTone::Ready,
                        &format!("Đã nạp {} ứng dụng.", self.apps.len()),
                        Some(100),
                        None,
                    );
                }
                WorkerEvent::ScoopSearched(entries) => {
                    self.scoop_results = entries;
                    self.render_scoop_picker();
                    if let Some(first) = self.scoop_results.first() {
                        let detail = self.format_scoop_entry_detail(first);
                        set_text(self.app_detail, &detail);
                        self.set_status(
                            StatusTone::Ready,
                            &format!(
                                "Tìm thấy {} gói ({} gói đã kiểm thử).",
                                self.scoop_results.len(),
                                self.scoop_results
                                    .iter()
                                    .filter(|s| s.tested_supported)
                                    .count()
                            ),
                            Some(100),
                            None,
                        );
                    } else {
                        set_text(
                            self.app_detail,
                            "Không thấy gói khớp hoặc máy đang mất mạng. Bấm 'Tìm kho gói' với ô trống khi có Internet hoặc cài từ bộ cài đã tải về USB.",
                        );
                        self.set_status(
                            StatusTone::Warn,
                            "Không tìm được gói trực tuyến (kiểm tra tên hoặc kết nối mạng).",
                            Some(0),
                            Some(RetryAction::SearchScoop(
                                get_text(self.app_edit_scoop_q).trim().to_string(),
                            )),
                        );
                    }
                }
                WorkerEvent::ScoopDownloaded(msg, dir, manifest_opt) => {
                    self.app_download_dir = dir.clone();
                    set_text(self.app_lbl_dl_dir, &format!("Thư mục bộ cài: {dir}"));
                    self.set_output_dir(dir);
                    if let Some(mp) = manifest_opt {
                        self.apps_manifest_path = Some(mp.clone());
                        if let Ok(loaded) =
                            load_app_backup_and_compare(Path::new(&mp), &self.logger)
                        {
                            self.apps = loaded.apps;
                            self.render_apps();
                        }
                    }
                    set_text(self.app_detail, &msg);
                    self.set_status(
                        StatusTone::Ready,
                        "Đã tải bộ cài về USB và kiểm tra SHA-256.",
                        Some(100),
                        None,
                    );
                    msg_info(self.hwnd, "Tải bộ cài", &msg);
                }
                WorkerEvent::AppsRestored(apps, cli, msg) => {
                    self.apps = apps;
                    self.last_cli_checks = cli;
                    self.render_apps();
                    set_text(self.app_detail, &msg);
                    self.set_status(
                        StatusTone::Ready,
                        "Hoàn tất xử lý cài ứng dụng.",
                        Some(100),
                        None,
                    );
                    msg_info(self.hwnd, "Ứng dụng", &msg);
                }
                WorkerEvent::CliChecked(cli, msg) => {
                    self.last_cli_checks = cli;
                    set_text(self.app_detail, &msg);
                    self.set_status(
                        StatusTone::Ready,
                        "Đã kiểm tra xong lệnh CLI trong PATH.",
                        Some(100),
                        None,
                    );
                }
                WorkerEvent::AppDataCandidatesLoaded(cands, uname, part, info) => {
                    self.ad_mode_restore = false;
                    self.ad_candidates = cands;
                    self.ad_source_username = uname;
                    self.ad_source_partition = part;
                    self.ad_checked_candidates = self
                        .ad_candidates
                        .iter()
                        .filter(|c| c.exists)
                        .map(|c| c.id.clone())
                        .collect();
                    self.render_app_data();
                    set_text(self.ad_detail, &info);
                    let found_cnt = self.ad_candidates.iter().filter(|c| c.exists).count();
                    set_text(
                        self.ov_home_state_note,
                        &format!(
                            "{}: {} {}",
                            self.tr("Trạng thái hiện tại", "Current status"),
                            found_cnt,
                            self.tr(
                                "mục cấu hình ứng dụng đã sẵn sàng sao lưu (bỏ qua Chrome, Edge).",
                                "app configuration items ready for backup (Chrome & Edge excluded).",
                            )
                        ),
                    );
                    self.set_status(
                        StatusTone::Ready,
                        &format!(
                            "{} {} {} ({} {}).",
                            self.tr("Đã quét", "Scanned"),
                            self.ad_candidates.len(),
                            self.tr("mục dữ liệu ứng dụng", "app-data presets"),
                            found_cnt,
                            self.tr("mục tìm thấy", "found")
                        ),
                        Some(0),
                        None,
                    );
                }
                WorkerEvent::AppDataBackupDone(msg, out_dir, partial) => {
                    if let Some(d) = out_dir {
                        self.set_output_dir(d);
                    }
                    set_text(self.ad_detail, &msg);
                    if partial {
                        self.set_status(
                            StatusTone::Warn,
                            "Sao lưu hoàn tất một phần — có mục bị lỗi hoặc bỏ qua.",
                            Some(100),
                            None,
                        );
                    } else {
                        self.set_status(
                            StatusTone::Ready,
                            "Đã sao lưu Dữ liệu ứng dụng ra USB.",
                            Some(100),
                            None,
                        );
                    }
                    msg_info(self.hwnd, "Dữ liệu app", &msg);
                }
                WorkerEvent::AppDataPreviewLoaded(manifest, previews) => {
                    self.ad_mode_restore = true;
                    let summary = format!(
                        "Bản sao lưu của '{}' ({}) lúc {} — {} mục\r\n{}",
                        manifest.source_username,
                        manifest.source_partition,
                        manifest.created_at,
                        previews.len(),
                        manifest.excluded_note
                    );
                    self.ad_manifest = Some(*manifest);
                    self.ad_restore_items = previews;
                    self.ad_checked_restore = self
                        .ad_restore_items
                        .iter()
                        .filter(|p| p.backup_exists)
                        .map(|p| p.item.id.clone())
                        .collect();
                    self.render_app_data();
                    set_text(self.ad_detail, &summary);
                    self.set_status(
                        StatusTone::Ready,
                        "Đã nạp xem trước Dữ liệu ứng dụng để phục hồi.",
                        Some(100),
                        None,
                    );
                }
                WorkerEvent::AppDataRestored(msg) => {
                    set_text(self.ad_detail, &msg);
                    self.set_status(
                        StatusTone::Ready,
                        "Khôi phục Dữ liệu ứng dụng hoàn tất.",
                        Some(100),
                        None,
                    );
                    msg_info(self.hwnd, "Dữ liệu app", &msg);
                }
                WorkerEvent::LivePathLoaded(snap) => {
                    self.current_path_snap = Some(snap);
                    if let Some(bk) = self.loaded_path_backup.clone() {
                        if let Ok(prev) = preview_path_restore(self.path_scope.clone(), &bk) {
                            self.path_edited_entries =
                                prev.items.iter().map(|i| i.raw_entry.clone()).collect();
                            self.path_checked =
                                prev.items.iter().map(|i| i.selected_by_default).collect();
                            self.path_preview = Some(prev);
                        }
                    }
                    self.render_path_preview();
                    self.set_status(
                        StatusTone::Ready,
                        "Đã đọc PATH hiện tại trên máy.",
                        Some(100),
                        None,
                    );
                }
                WorkerEvent::BackupPathLoaded(bk, prev) => {
                    if let Some(p) = &prev {
                        self.path_edited_entries =
                            p.items.iter().map(|i| i.raw_entry.clone()).collect();
                        self.path_checked = p.items.iter().map(|i| i.selected_by_default).collect();
                    }
                    self.loaded_path_backup = Some(bk);
                    self.path_preview = prev;
                    self.render_path_preview();
                    self.set_status(
                        StatusTone::Ready,
                        "Đã mở bản sao lưu PATH để xem trước.",
                        Some(100),
                        None,
                    );
                }
                WorkerEvent::PathApplied(msg, undo_opt) => {
                    if let Some(u) = undo_opt {
                        self.last_undo_path = Some(u);
                    }
                    set_text(self.path_detail, &msg);
                    self.set_status(
                        StatusTone::Ready,
                        "Đã cập nhật PATH an toàn.",
                        Some(100),
                        None,
                    );
                    msg_info(self.hwnd, "PATH", &msg);
                }
            }
        }
    }
}
