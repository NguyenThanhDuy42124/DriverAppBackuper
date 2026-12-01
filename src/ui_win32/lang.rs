use super::*;

impl AppUiState {
    pub unsafe fn apply_language(&mut self) {
        let t_admin = self.tr("Chạy quyền quản trị", "Run as Admin").to_string();
        let t_open_out = self.tr("Mở thư mục", "Open Folder").to_string();
        self.set_btn_text(IDC_BTN_ADMIN, self.btn_admin, &t_admin);
        self.set_btn_text(IDC_BTN_OPEN_OUTPUT, self.btn_open_output, &t_open_out);

        repopulate_combo(
            self.combo_mode,
            &[
                self.tr("Chế độ: Windows", "Mode: Windows"),
                self.tr("Chế độ: WinPE", "Mode: WinPE"),
            ],
        );

        let tab_titles = [
            self.tr("Tổng quan", "Overview"),
            self.tr("Driver", "Drivers"),
            self.tr("Ứng dụng", "Apps"),
            self.tr("Dữ liệu app", "App Data"),
            self.tr("PATH", "PATH"),
        ];
        for (idx, title) in tab_titles.iter().enumerate() {
            let mut w = to_wide_null(title);
            let item = TCITEMW {
                mask: TCIF_TEXT,
                dwState: 0,
                dwStateMask: 0,
                pszText: w.as_mut_ptr(),
                cchTextMax: w.len() as i32,
                iImage: 0,
                lParam: 0,
            };
            SendMessageW(self.tab_ctrl, 0x133D, idx, &item as *const _ as LPARAM);
        }

        // Tab 0 Home & Wizard
        set_text(
            self.ov_title,
            self.tr(
                "Sao lưu và khôi phục máy tính từ USB",
                "Back up and restore your PC from USB",
            ),
        );
        set_text(
            self.ov_subtitle,
            self.tr(
                "Chọn tác vụ bạn cần. Mọi thao tác giữ nguyên dữ liệu gốc và luôn xác nhận trước khi cài.",
                "Pick a task below. Your original data stays safe and installers ask confirmation first.",
            ),
        );
        set_text(
            self.ov_home_bk_title,
            self.tr(
                "Chuẩn bị trước khi cài lại Windows",
                "Before reinstalling Windows",
            ),
        );
        set_text(
            self.ov_home_bk_desc,
            self.tr(
                "Sao lưu driver, danh sách ứng dụng, cài đặt PowerToys/Terminal/PowerShell và PATH ra USB.",
                "Save drivers, app list, PowerToys/Terminal/PowerShell configs, and PATH onto a USB drive.",
            ),
        );
        let t_bk = self.tr("Tạo bản sao lưu", "Create Backup").to_string();
        self.set_btn_text(IDC_OV_HOME_BTN_BACKUP, self.ov_home_btn_backup, &t_bk);

        set_text(
            self.ov_home_rs_title,
            self.tr(
                "Khôi phục sau khi cài Windows",
                "After reinstalling Windows",
            ),
        );
        set_text(
            self.ov_home_rs_desc,
            self.tr(
                "Mở bản sao lưu đã tạo trên USB (hỗ trợ cả bản Python cũ) để xem nội dung và chọn phần cần khôi phục.",
                "Open an existing backup on USB (including older Python backups) to inspect and restore selected items.",
            ),
        );
        let t_rs = self.tr("Mở bản sao lưu", "Open Backup").to_string();
        self.set_btn_text(IDC_OV_HOME_BTN_RESTORE, self.ov_home_btn_restore, &t_rs);

        set_text(
            self.ov_home_pe_desc,
            self.tr(
                "Đang cứu ổ Windows khác bị lỗi khởi động hoặc muốn dùng chế độ USB cứu hộ (WinPE):",
                "Need to rescue an unbootable Windows drive or preview USB rescue mode (WinPE)?",
            ),
        );
        let t_pe = self.tr("Mở khu vực WinPE", "Open WinPE Mode").to_string();
        self.set_btn_text(IDC_OV_HOME_BTN_WINPE, self.ov_home_btn_winpe, &t_pe);

        set_text(
            self.ov_wz_step1_lbl,
            self.tr(
                "Chọn ổ USB hoặc thư mục lưu bản sao lưu:",
                "Choose USB drive or folder to save backup:",
            ),
        );
        let t_pick = self
            .tr("Chọn thư mục USB...", "Browse Folder...")
            .to_string();
        self.set_btn_text(IDC_OV_WZ_BTN_PICK_DEST, self.ov_wz_btn_pick_dest, &t_pick);
        set_text(
            self.ov_chk_drv,
            self.tr(
                "Driver cài thêm — giúp khôi phục mạng và thiết bị khi chưa có Internet",
                "Added hardware drivers — restore network & devices offline",
            ),
        );
        set_text(
            self.ov_chk_net,
            self.tr(
                "Gói cứu mạng và thông tin phần cứng — lưu riêng driver LAN/Wi-Fi ra USB",
                "Offline network rescue — LAN/Wi-Fi drivers and hardware report",
            ),
        );
        set_text(
            self.ov_chk_apps,
            self.tr(
                "Danh sách ứng dụng — lưu tên, ID và nguồn để đối chiếu sau khi cài lại",
                "Installed apps list — save IDs & versions for reinstall comparison",
            ),
        );
        set_text(
            self.ov_chk_appdata,
            self.tr(
                "Dữ liệu ứng dụng — PowerToys, Fastfetch, PowerShell, Terminal (bỏ qua Chrome, Edge)",
                "App configs — PowerToys, Fastfetch, PowerShell, Terminal (no Chrome/Edge)",
            ),
        );
        set_text(
            self.ov_chk_path,
            self.tr(
                "Biến môi trường PATH — khôi phục lệnh CLI của User và System PATH",
                "PATH variables — keep custom User and System CLI paths",
            ),
        );
        let t_back = self.tr("Quay lại", "Back").to_string();
        let t_home = self.tr("Về Tổng quan", "Overview Home").to_string();
        self.set_btn_text(IDC_OV_WZ_BTN_BACK, self.ov_wz_btn_back, &t_back);
        self.set_btn_text(IDC_OV_WZ_BTN_HOME, self.ov_wz_btn_home, &t_home);

        let t_chg = self.tr("Chọn bản khác...", "Open Another...").to_string();
        let t_op_home = self.tr("Về Tổng quan", "Home").to_string();
        let t_start_r = self
            .tr("Mở phần đầu tiên đã chọn", "Open First Selected")
            .to_string();
        let t_gd = self.tr("Mở Driver", "Open Drivers").to_string();
        let t_ga = self.tr("Mở Ứng dụng", "Open Apps").to_string();
        let t_gad = self.tr("Mở Dữ liệu app", "Open App Data").to_string();
        let t_gp = self.tr("Mở PATH", "Open PATH").to_string();
        self.set_btn_text(IDC_OV_OP_BTN_CHANGE, self.ov_op_btn_change, &t_chg);
        self.set_btn_text(IDC_OV_OP_BTN_HOME, self.ov_op_btn_home, &t_op_home);
        self.set_btn_text(IDC_OV_OP_BTN_START, self.ov_op_btn_start, &t_start_r);
        self.set_btn_text(IDC_OV_OP_BTN_GO_DRV, self.ov_op_btn_go_drv, &t_gd);
        self.set_btn_text(IDC_OV_OP_BTN_GO_APP, self.ov_op_btn_go_app, &t_ga);
        self.set_btn_text(IDC_OV_OP_BTN_GO_APPDATA, self.ov_op_btn_go_appdata, &t_gad);
        self.set_btn_text(IDC_OV_OP_BTN_GO_PATH, self.ov_op_btn_go_path, &t_gp);
        set_text(
            self.ov_chk_vault,
            self.tr(
                "Nâng cao: Gói mã hóa Wi-Fi && SSH (Argon2id + AES-256-GCM)",
                "Advanced: Encrypted Wi-Fi && SSH Vault (Argon2id + AES-256-GCM)",
            ),
        );
        let t_cfg_v = self
            .tr(
                "Chọn mạng/tệp & Đặt mật khẩu...",
                "Select Profiles & Password...",
            )
            .to_string();
        let t_open_v = self
            .tr("Mở gói Wi-Fi / SSH...", "Open Wi-Fi / SSH Vault...")
            .to_string();
        self.set_btn_text(IDC_OV_BTN_CFG_VAULT, self.ov_btn_cfg_vault, &t_cfg_v);
        self.set_btn_text(
            IDC_OV_OP_BTN_OPEN_VAULT,
            self.ov_op_btn_open_vault,
            &t_open_v,
        );

        // WinPE view
        set_text(
            self.ov_pe_alert,
            self.tr(
                "Chưa phát hiện ổ Windows nào. Nếu máy dùng ổ cứng NVMe/Intel VMD, hãy bấm 'Nạp driver ổ đĩa' (Drvload) rồi 'Quét lại ổ đĩa'.",
                "No Windows drive detected yet. Load storage controller drivers (.inf via Drvload) if needed, then scan drives again.",
            ),
        );
        let t_rescan = self.tr("Quét lại ổ đĩa", "Scan Drives Again").to_string();
        let t_disk_drv = self.tr("Nạp driver ổ đĩa", "Load Disk Driver").to_string();
        let t_pick_usb = self.tr("Chọn ổ USB...", "Choose USB...").to_string();
        let t_pe_exp = self
            .tr("Sao lưu driver từ bản Windows", "Export Windows Drivers")
            .to_string();
        let t_pe_add = self
            .tr(
                "Thêm driver vào Windows trên ổ đĩa",
                "Add Drivers to Windows",
            )
            .to_string();
        let t_pe_cfg = self
            .tr(
                "Lấy DS app, Dữ liệu và PATH về USB",
                "Export Apps, Data and PATH to USB",
            )
            .to_string();
        let t_pe_dl = self
            .tr("Nạp driver cho phiên cứu hộ", "Load Driver into WinPE")
            .to_string();
        let t_pe_win = self
            .tr("Chuyển về chế độ Windows", "Switch to Windows Mode")
            .to_string();
        self.set_btn_text(
            IDC_OV_PE_BTN_RESCAN_EMPTY,
            self.ov_pe_btn_rescan_empty,
            &t_rescan,
        );
        self.set_btn_text(
            IDC_OV_PE_BTN_DRVLOAD_EMPTY,
            self.ov_pe_btn_drvload_empty,
            &t_disk_drv,
        );
        self.set_btn_text(IDC_OV_PE_BTN_RESCAN, self.ov_pe_btn_rescan, &t_rescan);
        self.set_btn_text(IDC_OV_PE_BTN_PICK_USB, self.ov_pe_btn_pick_usb, &t_pick_usb);
        self.set_btn_text(IDC_OV_PE_BTN_EXP_DRV, self.ov_pe_btn_exp_drv, &t_pe_exp);
        self.set_btn_text(IDC_OV_PE_BTN_ADD_DRV, self.ov_pe_btn_add_drv, &t_pe_add);
        self.set_btn_text(IDC_OV_PE_BTN_EXP_CFG, self.ov_pe_btn_exp_cfg, &t_pe_cfg);
        self.set_btn_text(IDC_OV_PE_BTN_DRVLOAD, self.ov_pe_btn_drvload, &t_pe_dl);
        self.set_btn_text(IDC_OV_PE_BTN_BACK_WIN, self.ov_pe_btn_back_win, &t_pe_win);

        set_text(
            self.ov_pe_lbl_part,
            self.tr(
                "1. Bản Windows cần cứu (Ổ nguồn):",
                "1. Target Windows Drive (Source):",
            ),
        );
        set_text(
            self.ov_pe_lbl_profile,
            self.tr("2. Hồ sơ người dùng:", "2. User Profile:"),
        );
        set_text(
            self.ov_pe_lbl_usb,
            self.tr(
                "3. Ổ USB lưu backup (Ổ đích):",
                "3. Backup USB Drive (Destination):",
            ),
        );
        set_text(
            self.ov_pe_help,
            self.tr(
                "Kỹ thuật sử dụng: Sao lưu/Thêm driver dùng DISM (/Export-Driver, /Add-Driver); Nạp driver cho phiên cứu hộ dùng Drvload (Wi-Fi trong WinPE phụ thuộc gói có sẵn trong bản PE). Việc cài lại ứng dụng và cập nhật PATH thực hiện sau khi khởi động vào Windows.",
                "Engine notes: DISM exports/injects drivers on offline Windows; Drvload loads immediate WinPE drivers (WinPE Wi-Fi depends on PE image components). App install & target PATH restore run after booting Windows.",
            ),
        );

        // Tab 1 Drivers
        let d_scan = self.tr("Quét lại", "Rescan").to_string();
        let d_all = self
            .tr("Chọn tất cả đang hiển thị", "Select All Visible")
            .to_string();
        let d_none = self.tr("Bỏ chọn", "Clear").to_string();
        let d_rest = self
            .tr("Cài driver từ thư mục", "Install Driver Folder")
            .to_string();
        let d_bks = self
            .tr("Xem trước & Sao lưu...", "Preview & Export...")
            .to_string();
        let d_rep = self
            .tr("Lưu thông tin ra USB", "Save Hardware Info")
            .to_string();
        let d_cat = self
            .tr("Tìm trên Microsoft", "Lookup on Microsoft")
            .to_string();
        let d_dl = self
            .tr("Nạp vào phiên cứu hộ", "Load into WinPE")
            .to_string();
        let d_sdio = self
            .tr("Mở SDIO ngoại tuyến (USB)", "Open Offline SDIO (USB)")
            .to_string();
        self.set_btn_text(IDC_DRV_BTN_SCAN, self.drv_btn_scan, &d_scan);
        self.set_btn_text(IDC_DRV_BTN_SEL_ALL, self.drv_btn_sel_all, &d_all);
        self.set_btn_text(IDC_DRV_BTN_UNSEL, self.drv_btn_unsel, &d_none);
        self.set_btn_text(IDC_DRV_BTN_RESTORE, self.drv_btn_restore, &d_rest);
        self.set_btn_text(IDC_DRV_BTN_BACKUP_SEL, self.drv_btn_bk_sel, &d_bks);
        self.set_btn_text(IDC_DRV_BTN_USB_REPORT, self.drv_btn_usb_rep, &d_rep);
        self.set_btn_text(IDC_DRV_BTN_CATALOG, self.drv_btn_catalog, &d_cat);
        self.set_btn_text(IDC_DRV_BTN_DRVLOAD, self.drv_btn_drvload, &d_dl);
        self.set_btn_text(IDC_DRV_BTN_SDIO, self.drv_btn_sdio, &d_sdio);

        // Tab 2 Apps
        let a_load = self.tr("Quét app trên máy", "Scan Apps").to_string();
        let a_open = self.tr("Mở backup app", "Open Backup").to_string();
        let a_save = self.tr("Lưu danh sách", "Save List").to_string();
        let a_all = self.tr("Chọn tất cả", "Select All").to_string();
        let a_none = self.tr("Bỏ chọn", "Clear").to_string();
        let a_sc_s = self.tr("Tìm kho gói", "Search Catalog").to_string();
        let a_sc_d = self.tr("Tải bộ cài về USB", "Download to USB").to_string();
        let a_pi = self.tr("Nơi cài đặt...", "Install Dir...").to_string();
        let a_rest = self.tr("Cài app đã chọn", "Install Selected").to_string();
        let a_chk = self.tr("Kiểm tra lệnh CLI", "Check CLI").to_string();
        let a_fix = self.tr("Thêm PATH cho lệnh", "Fix CLI PATH").to_string();
        self.set_btn_text(IDC_APP_BTN_LOAD, self.app_btn_load, &a_load);
        self.set_btn_text(IDC_APP_BTN_OPEN_BK, self.app_btn_open_bk, &a_open);
        self.set_btn_text(IDC_APP_BTN_SAVE, self.app_btn_save, &a_save);
        self.set_btn_text(IDC_APP_BTN_SEL_ALL, self.app_btn_sel_all, &a_all);
        self.set_btn_text(IDC_APP_BTN_UNSEL, self.app_btn_unsel, &a_none);
        self.set_btn_text(IDC_APP_BTN_SCOOP_SEARCH, self.app_btn_scoop_search, &a_sc_s);
        self.set_btn_text(IDC_APP_BTN_SCOOP_DL, self.app_btn_scoop_dl, &a_sc_d);
        self.set_btn_text(IDC_APP_BTN_PICK_INST_DIR, self.app_btn_pick_inst, &a_pi);
        self.set_btn_text(IDC_APP_BTN_RESTORE, self.app_btn_restore, &a_rest);
        self.set_btn_text(IDC_APP_BTN_CHECK_CLI, self.app_btn_check_cli, &a_chk);
        self.set_btn_text(IDC_APP_BTN_FIX_CLI, self.app_btn_fix_cli, &a_fix);
        set_text(
            self.app_lbl_online,
            self.tr(
                "Kho gói trực tuyến (Scoop — cần mạng; chỉ tải tự động gói đã kiểm thử, gói có script/phụ thuộc hiện Cài thủ công):",
                "Online catalog (Scoop — requires Internet; auto-download limited to tested packages, scripted ones show Manual install):",
            ),
        );

        // Tab 3 App Data
        let ad_l = self
            .tr("Quét máy hiện tại", "Scan Active Profile")
            .to_string();
        let ad_w = self
            .tr("Quét từ hồ sơ WinPE", "Scan WinPE Profile")
            .to_string();
        let ad_f = self
            .tr("Thêm tệp / tài liệu", "Add File / Export")
            .to_string();
        let ad_d = self.tr("Thêm thư mục", "Add Folder").to_string();
        let ad_o = self
            .tr("Mở backup dữ liệu app", "Open App Data Backup")
            .to_string();
        let ad_b = self.tr("Sao lưu ra USB", "Backup to USB").to_string();
        let ad_r = self
            .tr("Khôi phục vào máy đích", "Restore to Active PC")
            .to_string();
        let ad_z = self.tr("Thêm ZaloData", "Add ZaloData").to_string();
        let ad_v = self
            .tr("Gói mã hóa Wi-Fi / SSH", "Wi-Fi / SSH Vault")
            .to_string();
        self.set_btn_text(IDC_AD_BTN_SCAN_LIVE, self.ad_btn_scan_live, &ad_l);
        self.set_btn_text(IDC_AD_BTN_SCAN_WINPE, self.ad_btn_scan_winpe, &ad_w);
        self.set_btn_text(IDC_AD_BTN_ADD_FILE, self.ad_btn_add_file, &ad_f);
        self.set_btn_text(IDC_AD_BTN_ADD_FOLDER, self.ad_btn_add_folder, &ad_d);
        self.set_btn_text(IDC_AD_BTN_OPEN_MANIFEST, self.ad_btn_open_manifest, &ad_o);
        self.set_btn_text(IDC_AD_BTN_SEL_ALL, self.ad_btn_sel_all, &a_all);
        self.set_btn_text(IDC_AD_BTN_UNSEL, self.ad_btn_unsel, &a_none);
        self.set_btn_text(IDC_AD_BTN_BACKUP, self.ad_btn_backup, &ad_b);
        self.set_btn_text(IDC_AD_BTN_RESTORE, self.ad_btn_restore, &ad_r);
        self.set_btn_text(IDC_AD_BTN_ADD_ZALO, self.ad_btn_add_zalo, &ad_z);
        self.set_btn_text(IDC_AD_BTN_VAULT, self.ad_btn_vault, &ad_v);

        // Tab 4 PATH
        let p_l = self
            .tr("Đọc PATH hiện tại", "Read Current PATH")
            .to_string();
        let p_b = self.tr("Sao lưu PATH", "Backup PATH").to_string();
        let p_o = self.tr("Mở file PATH", "Open PATH File").to_string();
        let p_ap = self.tr("Cập nhật mục chọn", "Apply Edit").to_string();
        let p_sg = self.tr("Dùng gợi ý", "Use Suggestion").to_string();
        let p_m = self
            .tr("Thêm các mục đã chọn vào PATH", "Merge Selected into PATH")
            .to_string();
        let p_u = self.tr("Hoàn tác User PATH", "Undo User PATH").to_string();
        self.set_btn_text(IDC_PATH_BTN_LOAD, self.path_btn_load, &p_l);
        self.set_btn_text(IDC_PATH_BTN_BACKUP, self.path_btn_backup, &p_b);
        self.set_btn_text(IDC_PATH_BTN_OPEN_BK, self.path_btn_open_bk, &p_o);
        self.set_btn_text(IDC_PATH_BTN_APPLY_EDIT, self.path_btn_apply_edit, &p_ap);
        self.set_btn_text(IDC_PATH_BTN_SUGGEST, self.path_btn_suggest, &p_sg);
        self.set_btn_text(IDC_PATH_BTN_MERGE, self.path_btn_merge, &p_m);
        self.set_btn_text(IDC_PATH_BTN_UNDO, self.path_btn_undo, &p_u);
        set_text(
            self.path_chk_sys,
            self.tr(
                "Xác nhận ghi vào System PATH (ảnh hưởng mọi tài khoản)",
                "Confirm System PATH write (applies machine-wide)",
            ),
        );

        // Combo filters, Cue placeholders & Column headers
        repopulate_combo(
            self.drv_combo_filter,
            &[
                self.tr("Hiển thị: Theo phạm vi", "View: Active scope"),
                self.tr(
                    "Tất cả thiết bị & Store (gồm thiếu/lỗi)",
                    "All devices & Store (incl. missing)",
                ),
                self.tr("Thiếu / lỗi driver", "Missing / problem drivers"),
            ],
        );
        repopulate_combo(
            self.drv_combo_scope,
            &[
                self.tr("Phạm vi: Chỉ driver mạng", "Scope: Network only"),
                self.tr("Phạm vi: Ngoài mạng (bên thứ 3)", "Scope: Non-network"),
                self.tr("Phạm vi: Tất cả bên thứ ba", "Scope: All 3rd-party"),
                self.tr("Phạm vi: Mục đã chọn", "Scope: Selected packages"),
            ],
        );
        self.update_driver_selection_label();
        repopulate_combo(
            self.app_combo_src,
            &[
                self.tr("Mọi nguồn", "All sources"),
                "winget",
                "scoop",
                "registry",
                "msstore",
            ],
        );
        repopulate_combo(
            self.app_combo_status,
            &[
                self.tr("Mọi trạng thái", "All statuses"),
                self.tr("Đã cài", "Installed"),
                self.tr("Chưa cài", "Not installed"),
                self.tr("Khác phiên bản", "Version mismatch"),
                self.tr("Chưa xác minh", "Unverified"),
            ],
        );
        repopulate_combo(
            self.path_combo_scope,
            &[
                self.tr("PATH người dùng (HKCU)", "User PATH (HKCU)"),
                self.tr("PATH hệ thống (HKLM)", "System PATH (HKLM)"),
            ],
        );
        if self.scoop_results.is_empty() {
            repopulate_combo(
                self.app_combo_scoop_pick,
                &[self.tr("Bấm Tìm kho gói...", "Click Search Catalog...")],
            );
        }
        set_cue(
            self.drv_edit_search,
            self.tr(
                "Tìm tên thiết bị, INF, hãng hoặc Hardware ID...",
                "Search device, INF, provider, or Hardware ID...",
            ),
        );
        set_cue(
            self.app_edit_search,
            self.tr(
                "Tìm tên ứng dụng hoặc ID...",
                "Search app name or package ID...",
            ),
        );
        set_cue(
            self.app_edit_scoop_q,
            self.tr(
                "Nhập tên gói Scoop (vd: git, 7zip, ripgrep)...",
                "Enter Scoop package (e.g. git, 7zip, ripgrep)...",
            ),
        );
        set_cue(
            self.path_edit_sel,
            self.tr(
                "Chọn dòng trên để sửa hoặc dùng gợi ý...",
                "Select a row above to edit or apply suggestion...",
            ),
        );
        lv_set_col_title(
            self.ov_op_list,
            0,
            self.tr("Thành phần trong backup", "Backup Component"),
        );
        lv_set_col_title(self.ov_op_list, 1, self.tr("Số lượng", "Items"));
        lv_set_col_title(self.ov_op_list, 2, self.tr("Trạng thái", "Status"));
        lv_set_col_title(
            self.ov_op_list,
            3,
            self.tr("Hướng dẫn khôi phục", "Restore Guidance"),
        );
        lv_set_col_title(
            self.drv_list,
            0,
            self.tr("Thiết bị / Gói Driver", "Device / Driver Package"),
        );
        lv_set_col_title(self.drv_list, 1, self.tr("INF / Tệp gốc", "INF / Original"));
        lv_set_col_title(
            self.drv_list,
            2,
            self.tr("Nhà cung cấp & Phiên bản", "Provider & Version"),
        );
        lv_set_col_title(
            self.drv_list,
            3,
            self.tr("Trạng thái & Phân nhóm", "Status & Group"),
        );
        if !self.drivers.is_empty() || !self.driver_packages.is_empty() {
            self.render_drivers();
        }
        lv_set_col_title(self.app_list, 0, self.tr("Ứng dụng", "Application"));
        lv_set_col_title(self.app_list, 1, self.tr("Mã / ID", "Package ID"));
        lv_set_col_title(self.app_list, 2, self.tr("Phiên bản", "Version"));
        lv_set_col_title(self.app_list, 3, self.tr("Nguồn", "Source"));
        lv_set_col_title(self.app_list, 4, self.tr("Trạng thái", "Status"));
        lv_set_col_title(
            self.app_list,
            5,
            self.tr("Bộ cài ngoại tuyến / Ghi chú", "Offline Installer / Notes"),
        );
        lv_set_col_title(self.ad_list, 0, self.tr("Tên mục", "Item"));
        lv_set_col_title(self.ad_list, 1, self.tr("Phân loại", "Category"));
        lv_set_col_title(
            self.ad_list,
            2,
            self.tr("Nguồn / Thống kê", "Source / Stats"),
        );
        lv_set_col_title(
            self.ad_list,
            3,
            self.tr("Vị trí trong hồ sơ", "Profile Target"),
        );
        lv_set_col_title(self.ad_list, 4, self.tr("Trạng thái", "Status"));
        lv_set_col_title(self.path_list, 1, self.tr("Đường dẫn gốc", "Raw Entry"));
        lv_set_col_title(
            self.path_list,
            2,
            self.tr("Mở rộng trên máy", "Expanded on PC"),
        );
        lv_set_col_title(self.path_list, 3, self.tr("Trạng thái", "Status"));
        lv_set_col_title(self.path_list, 4, self.tr("Ghi chú", "Notes"));
        if self.app_download_dir.is_empty() {
            set_text(
                self.app_lbl_dl_dir,
                self.tr("Thư mục chứa bộ cài: —", "Installer folder: —"),
            );
        } else {
            set_text(
                self.app_lbl_dl_dir,
                &format!(
                    "{}: {}",
                    self.tr("Thư mục chứa bộ cài", "Installer folder"),
                    self.app_download_dir
                ),
            );
        }
        if !self.ad_candidates.is_empty() {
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
        } else if self.bundle_inspect.is_none() {
            set_text(
                self.ov_home_state_note,
                self.tr("Chưa mở bản sao lưu nào.", "No backup opened yet."),
            );
        }

        // Footer
        self.footer_badge_text = match self.status_tone {
            StatusTone::Ready => self.tr("Sẵn sàng", "Ready").to_string(),
            StatusTone::Info => self.tr("Đang chạy", "Running").to_string(),
            StatusTone::Warn => self.tr("Lưu ý", "Notice").to_string(),
            StatusTone::Error => self.tr("Lỗi", "Error").to_string(),
        };
        let f_retry = self.tr("Thử lại", "Retry").to_string();
        let f_tog = if self.log_expanded {
            self.tr("Ẩn chi tiết (-)", "Hide details (-)").to_string()
        } else {
            self.tr("Xem chi tiết (+)", "Show details (+)").to_string()
        };
        self.set_btn_text(IDC_FOOTER_BTN_RETRY, self.footer_btn_retry, &f_retry);
        self.set_btn_text(IDC_FOOTER_BTN_TOGGLE, self.footer_btn_toggle, &f_tog);

        self.refresh_overview_dynamic_text();
        self.refresh_sys_banner();
    }

    pub unsafe fn refresh_overview_dynamic_text(&mut self) {
        // Wizard step bar & button copy
        let s1 = self.tr("1. Chọn ổ đích", "1. Destination");
        let s2 = self.tr("2. Chọn nội dung", "2. Contents");
        let s3 = self.tr("3. Xem lại và Bắt đầu", "3. Review and Start");
        let bar = match self.ov_view {
            OverviewView::BackupStep1 => format!("[{s1}]   ->   {s2}   ->   {s3}"),
            OverviewView::BackupStep2 => format!("{s1}   ->   [{s2}]   ->   {s3}"),
            OverviewView::BackupStep3 => format!("{s1}   ->   {s2}   ->   [{s3}]"),
            _ => String::new(),
        };
        set_text(self.ov_step_bar, &bar);

        if self.chk_vault {
            let v_txt = format!(
                "{}: {} {}, {} {}",
                self.tr("Gói mã hóa đang bật", "Vault enabled"),
                self.selected_wifi_profiles.len(),
                self.tr("hồ sơ Wi-Fi", "Wi-Fi"),
                self.selected_ssh_files.len(),
                self.tr(
                    "tệp SSH (mở lại bằng mật khẩu)",
                    "SSH files (password unlock)"
                )
            );
            set_text(self.ov_wz_content_help, &v_txt);
        } else {
            set_text(
                self.ov_wz_content_help,
                self.tr(
                    "Gợi ý: Nên giữ tất cả mục mặc định nếu sắp cài lại toàn bộ Windows.",
                    "Tip: Keep all default items checked if reinstalling Windows completely.",
                ),
            );
        }

        let next_txt = match self.ov_view {
            OverviewView::BackupStep1 => self
                .tr("Tiếp tục: Chọn nội dung", "Next: Contents")
                .to_string(),
            OverviewView::BackupStep2 => self.tr("Tiếp tục: Xem lại", "Next: Review").to_string(),
            OverviewView::BackupStep3 => self.tr("Bắt đầu sao lưu", "Start Backup").to_string(),
            _ => self.tr("Tiếp tục", "Continue").to_string(),
        };
        self.set_btn_text(IDC_OV_WZ_BTN_NEXT, self.ov_wz_btn_next, &next_txt);

        let dest = get_text(self.ov_wz_edit_dest).trim().to_string();
        let sys_drive = std::env::var("SystemDrive")
            .unwrap_or_else(|_| "C:".to_string())
            .to_ascii_lowercase();
        if dest.is_empty() {
            self.warn_ctrls.remove(&IDC_OV_WZ_DRIVE_HELP);
            set_text(
                self.ov_wz_drive_help,
                self.tr(
                    "Chọn ổ USB hoặc ổ đĩa khác (tránh ổ đang cài Windows) để không mất dữ liệu khi cài lại máy.",
                    "Pick an external USB or separate drive (avoid Windows system drive) to protect data during reinstall.",
                ),
            );
        } else if dest.to_ascii_lowercase().starts_with(&sys_drive) {
            self.warn_ctrls.insert(IDC_OV_WZ_DRIVE_HELP);
            set_text(
                self.ov_wz_drive_help,
                self.tr(
                    "Cảnh báo: Thư mục đích nằm trên ổ chứa Windows. Nếu sắp format ổ này, hãy chuyển sang USB ngoài.",
                    "Warning: Destination is on the Windows system drive. Pick a USB drive before formatting Windows.",
                ),
            );
        } else {
            self.warn_ctrls.remove(&IDC_OV_WZ_DRIVE_HELP);
            set_text(
                self.ov_wz_drive_help,
                self.tr(
                    "Đích hợp lệ (ngoài ổ Windows hệ thống). Đường dẫn tương đối giữ khả năng tìm bộ cài khi đổi ký tự USB.",
                    "Safe external target. Relative manifest paths stay valid even if USB drive letters change.",
                ),
            );
        }

        if self.ov_view == OverviewView::BackupStep3 {
            let src_info = self
                .system_info
                .as_ref()
                .map(|s| format!("{} ({} - {})", s.model, s.os_name, s.username))
                .unwrap_or_else(|| "Windows hiện tại".to_string());
            let mut picked: Vec<String> = Vec::new();
            if self.chk_state[0] {
                picked.push(
                    self.tr(
                        "- Driver phần cứng cài thêm (bên thứ 3)",
                        "- 3rd-party hardware drivers",
                    )
                    .to_string(),
                );
            }
            if self.chk_state[1] {
                picked.push(
                    self.tr(
                        "- Gói cứu mạng + báo cáo Hardware ID ra USB",
                        "- Network rescue drivers + Hardware ID report",
                    )
                    .to_string(),
                );
            }
            if self.chk_state[2] {
                let app_slice: Vec<AppEntry> = if !self.selected_app_ids.is_empty() {
                    self.apps
                        .iter()
                        .filter(|a| self.selected_app_ids.contains(&a.id))
                        .cloned()
                        .collect()
                } else {
                    self.apps.clone()
                };
                let offline_cnt = count_available_app_installers(&app_slice, None);
                picked.push(format!(
                    "{} ({} app danh sách, {} bộ cài offline có sẵn)",
                    self.tr(
                        "- Danh sách ứng dụng đã cài",
                        "- Installed applications list",
                    ),
                    app_slice.len(),
                    offline_cnt
                ));
            }
            if self.chk_state[3] {
                picked.push(
                    self.tr(
                        "- Dữ liệu & cấu hình ứng dụng (không Chrome/Edge)",
                        "- App data & configs (no Chrome/Edge)",
                    )
                    .to_string(),
                );
            }
            if self.chk_state[4] {
                picked.push(
                    self.tr(
                        "- Biến môi trường PATH (User & System)",
                        "- User & System PATH variables",
                    )
                    .to_string(),
                );
            }
            if self.chk_vault {
                let pw_set = self
                    .vault_password
                    .as_ref()
                    .map(|p| !p.is_empty())
                    .unwrap_or(false);
                picked.push(format!(
                    "- {} ({} Wi-Fi, {} SSH; {})",
                    self.tr(
                        "Gói mã hóa Wi-Fi & SSH (Argon2id + AES-256-GCM)",
                        "Encrypted Wi-Fi & SSH Vault (Argon2id + AES-256-GCM)",
                    ),
                    self.selected_wifi_profiles.len(),
                    self.selected_ssh_files.len(),
                    if pw_set {
                        self.tr("đã đặt mật khẩu", "password set")
                    } else {
                        self.tr("chưa đặt mật khẩu — cần cấu hình", "password missing")
                    }
                ));
            }
            if picked.is_empty() {
                picked.push(
                    self.tr(
                        "(Chưa chọn nội dung nào — bấm Quay lại để tích ít nhất 1 mục)",
                        "(No item selected — go back to pick at least 1 item)",
                    )
                    .to_string(),
                );
            }
            let review = format!(
                "{}: {}\r\n{}: {}\r\n\r\n{}:\r\n{}\r\n\r\n{}",
                self.tr("Ổ nguồn sao lưu", "Source PC"),
                src_info,
                self.tr("Nơi lưu bản sao lưu (Đích)", "Backup destination"),
                if dest.is_empty() {
                    self.tr(
                        "(Chưa chọn — quay lại Bước 1 để chọn USB)",
                        "(Not selected — go back to Step 1)",
                    )
                } else {
                    &dest
                },
                self.tr("Nội dung sẽ sao lưu", "Items included"),
                picked.join("\r\n"),
                self.tr(
                    "Lưu ý: Sao lưu hoàn toàn ngoại tuyến, không yêu cầu Internet và không ghi thay đổi lên hệ thống.",
                    "Note: Backup works offline, needs no Internet, and makes zero changes to Windows settings.",
                )
            );
            set_text(self.ov_wz_review_edit, &review);
            let any_picked = self.chk_state.iter().any(|&b| b) || self.chk_vault;
            EnableWindow(
                self.ov_wz_btn_next,
                if !dest.is_empty() && any_picked { 1 } else { 0 },
            );
        } else {
            EnableWindow(self.ov_wz_btn_next, 1);
        }
    }

    pub unsafe fn refresh_sys_banner(&mut self) {
        let winpe = self.is_winpe_view();
        self.top_badge_tone = if winpe {
            StatusTone::Info
        } else {
            StatusTone::Ready
        };
        self.top_badge_text = if winpe {
            self.tr("WinPE Cứu hộ", "WinPE Rescue").to_string()
        } else {
            self.tr("Windows", "Windows").to_string()
        };
        if let Some(sys) = &self.system_info {
            let priv_txt = if sys.is_admin {
                "Admin"
            } else {
                self.tr("Thường", "Standard")
            };
            set_text(
                self.lbl_sys,
                &format!(
                    "{} • {} ({}) • {} • {}",
                    sys.model, sys.os_name, sys.architecture, priv_txt, sys.username
                ),
            );
            ShowWindow(self.btn_admin, if sys.is_admin { SW_HIDE } else { SW_SHOW });
        }
        InvalidateRect(self.top_badge, std::ptr::null(), 1);
    }
}
