use super::*;

pub fn create_initial_state(dpi_override: Option<i32>) -> AppUiState {
    let logger = Arc::new(AppLogger::new(AppLogger::default_log_path()));
    let (tx, rx) = mpsc::channel();
    unsafe {
        AppUiState {
            hwnd: std::ptr::null_mut(),
            dpi_override,
            font_body: std::ptr::null_mut(),
            font_bold: std::ptr::null_mut(),
            font_section: std::ptr::null_mut(),
            font_title: std::ptr::null_mut(),
            font_small: std::ptr::null_mut(),
            br_window: CreateSolidBrush(COL_BG_WINDOW),
            br_surface: CreateSolidBrush(COL_BG_SURFACE),
            br_subtle: CreateSolidBrush(COL_BG_SUBTLE),
            br_warn: CreateSolidBrush(COL_WARN_BG),
            br_info: CreateSolidBrush(COL_INFO_BG),
            br_err: CreateSolidBrush(COL_ERR_BG),
            cards: Vec::new(),
            surface_ctrls: HashSet::new(),
            subtle_ctrls: HashSet::new(),
            warn_ctrls: HashSet::new(),
            info_ctrls: HashSet::new(),
            btn_roles: HashMap::new(),
            btn_titles: HashMap::new(),
            logger,
            tx,
            rx,
            lang: Lang::Vi,
            active_tab: 0,
            force_winpe_view: false,
            ov_view: OverviewView::Home,
            log_expanded: false,
            last_retry: None,
            status_tone: StatusTone::Ready,
            top_badge_tone: StatusTone::Ready,
            top_badge_text: "Windows".to_string(),
            footer_badge_text: "Sẵn sàng".to_string(),
            system_info: None,
            partitions: Vec::new(),
            storage_drives: Vec::new(),
            bundle_inspect: None,
            opened_restore_picks: [true; 6],
            chk_vault: false,
            usb_candidates: Vec::new(),
            recent_usb: load_recent_usb_selection(),
            storage_f6_dir: None,
            sdio_exe_path: None,
            selected_wifi_profiles: Vec::new(),
            selected_ssh_files: Vec::new(),
            sample_wifi_profiles: None,
            sample_ssh_files: None,
            vault_password: None,
            output_dir: String::new(),
            winpe_usb_dir: String::new(),
            backup_dest_dir: String::new(),
            chk_state: [true; 5],
            drivers: Vec::new(),
            driver_packages: Vec::new(),
            driver_rows: Vec::new(),
            visible_driver_indices: Vec::new(),
            selected_driver_infs: HashSet::new(),
            focused_driver_idx: None,
            apps: Vec::new(),
            visible_app_indices: Vec::new(),
            selected_app_ids: HashSet::new(),
            apps_manifest_path: None,
            app_download_dir: String::new(),
            scoop_results: Vec::new(),
            last_cli_checks: Vec::new(),
            ad_mode_restore: false,
            ad_candidates: Vec::new(),
            ad_checked_candidates: HashSet::new(),
            ad_restore_items: Vec::new(),
            ad_checked_restore: HashSet::new(),
            ad_source_username: String::new(),
            ad_source_partition: String::new(),
            ad_manifest: None,
            path_scope: PathScope::User,
            current_path_snap: None,
            loaded_path_backup: None,
            path_preview: None,
            path_edited_entries: Vec::new(),
            path_checked: Vec::new(),
            last_undo_path: None,
            is_populating: false,

            top_badge: std::ptr::null_mut(),
            lbl_sys: std::ptr::null_mut(),
            combo_lang: std::ptr::null_mut(),
            combo_mode: std::ptr::null_mut(),
            btn_admin: std::ptr::null_mut(),
            btn_open_output: std::ptr::null_mut(),
            tab_ctrl: std::ptr::null_mut(),

            ov_title: std::ptr::null_mut(),
            ov_subtitle: std::ptr::null_mut(),
            ov_home_bk_title: std::ptr::null_mut(),
            ov_home_bk_desc: std::ptr::null_mut(),
            ov_home_btn_backup: std::ptr::null_mut(),
            ov_home_rs_title: std::ptr::null_mut(),
            ov_home_rs_desc: std::ptr::null_mut(),
            ov_home_btn_restore: std::ptr::null_mut(),
            ov_home_pe_desc: std::ptr::null_mut(),
            ov_home_btn_winpe: std::ptr::null_mut(),
            ov_home_state_note: std::ptr::null_mut(),

            ov_step_bar: std::ptr::null_mut(),
            ov_wz_step1_lbl: std::ptr::null_mut(),
            ov_wz_combo_drive: std::ptr::null_mut(),
            ov_wz_edit_dest: std::ptr::null_mut(),
            ov_wz_btn_pick_dest: std::ptr::null_mut(),
            ov_wz_drive_help: std::ptr::null_mut(),
            ov_chk_drv: std::ptr::null_mut(),
            ov_chk_net: std::ptr::null_mut(),
            ov_chk_apps: std::ptr::null_mut(),
            ov_chk_appdata: std::ptr::null_mut(),
            ov_chk_path: std::ptr::null_mut(),
            ov_chk_vault: std::ptr::null_mut(),
            ov_btn_cfg_vault: std::ptr::null_mut(),
            ov_wz_content_help: std::ptr::null_mut(),
            ov_wz_review_edit: std::ptr::null_mut(),
            ov_wz_btn_back: std::ptr::null_mut(),
            ov_wz_btn_next: std::ptr::null_mut(),
            ov_wz_btn_home: std::ptr::null_mut(),

            ov_op_path_lbl: std::ptr::null_mut(),
            ov_op_btn_change: std::ptr::null_mut(),
            ov_op_btn_home: std::ptr::null_mut(),
            ov_op_list: std::ptr::null_mut(),
            ov_op_help: std::ptr::null_mut(),
            ov_op_btn_start: std::ptr::null_mut(),
            ov_op_btn_go_drv: std::ptr::null_mut(),
            ov_op_btn_go_app: std::ptr::null_mut(),
            ov_op_btn_go_appdata: std::ptr::null_mut(),
            ov_op_btn_go_path: std::ptr::null_mut(),
            ov_op_btn_open_vault: std::ptr::null_mut(),

            ov_pe_alert: std::ptr::null_mut(),
            ov_pe_btn_rescan_empty: std::ptr::null_mut(),
            ov_pe_btn_drvload_empty: std::ptr::null_mut(),
            ov_pe_lbl_part: std::ptr::null_mut(),
            ov_pe_combo_part: std::ptr::null_mut(),
            ov_pe_btn_rescan: std::ptr::null_mut(),
            ov_pe_lbl_profile: std::ptr::null_mut(),
            ov_pe_combo_profile: std::ptr::null_mut(),
            ov_pe_lbl_usb: std::ptr::null_mut(),
            ov_pe_combo_usb: std::ptr::null_mut(),
            ov_pe_btn_pick_usb: std::ptr::null_mut(),
            ov_pe_pair_banner: std::ptr::null_mut(),
            ov_pe_btn_exp_drv: std::ptr::null_mut(),
            ov_pe_btn_add_drv: std::ptr::null_mut(),
            ov_pe_btn_exp_cfg: std::ptr::null_mut(),
            ov_pe_btn_drvload: std::ptr::null_mut(),
            ov_pe_help: std::ptr::null_mut(),
            ov_pe_btn_back_win: std::ptr::null_mut(),

            drv_edit_search: std::ptr::null_mut(),
            drv_combo_filter: std::ptr::null_mut(),
            drv_combo_scope: std::ptr::null_mut(),
            drv_btn_scan: std::ptr::null_mut(),
            drv_btn_sel_all: std::ptr::null_mut(),
            drv_btn_unsel: std::ptr::null_mut(),
            drv_lbl_sel_count: std::ptr::null_mut(),
            drv_btn_restore: std::ptr::null_mut(),
            drv_btn_bk_sel: std::ptr::null_mut(),
            drv_btn_usb_rep: std::ptr::null_mut(),
            drv_btn_catalog: std::ptr::null_mut(),
            drv_btn_drvload: std::ptr::null_mut(),
            drv_btn_sdio: std::ptr::null_mut(),
            drv_list: std::ptr::null_mut(),
            drv_detail: std::ptr::null_mut(),

            app_edit_search: std::ptr::null_mut(),
            app_combo_src: std::ptr::null_mut(),
            app_combo_status: std::ptr::null_mut(),
            app_btn_load: std::ptr::null_mut(),
            app_btn_open_bk: std::ptr::null_mut(),
            app_btn_save: std::ptr::null_mut(),
            app_btn_sel_all: std::ptr::null_mut(),
            app_btn_unsel: std::ptr::null_mut(),
            app_lbl_online: std::ptr::null_mut(),
            app_edit_scoop_q: std::ptr::null_mut(),
            app_btn_scoop_search: std::ptr::null_mut(),
            app_combo_scoop_pick: std::ptr::null_mut(),
            app_btn_scoop_dl: std::ptr::null_mut(),
            app_lbl_dl_dir: std::ptr::null_mut(),
            app_edit_inst_dir: std::ptr::null_mut(),
            app_btn_pick_inst: std::ptr::null_mut(),
            app_btn_restore: std::ptr::null_mut(),
            app_btn_check_cli: std::ptr::null_mut(),
            app_btn_fix_cli: std::ptr::null_mut(),
            app_list: std::ptr::null_mut(),
            app_detail: std::ptr::null_mut(),

            ad_btn_scan_live: std::ptr::null_mut(),
            ad_btn_scan_winpe: std::ptr::null_mut(),
            ad_btn_add_file: std::ptr::null_mut(),
            ad_btn_add_folder: std::ptr::null_mut(),
            ad_btn_open_manifest: std::ptr::null_mut(),
            ad_btn_sel_all: std::ptr::null_mut(),
            ad_btn_unsel: std::ptr::null_mut(),
            ad_btn_backup: std::ptr::null_mut(),
            ad_btn_restore: std::ptr::null_mut(),
            ad_btn_add_zalo: std::ptr::null_mut(),
            ad_btn_vault: std::ptr::null_mut(),
            ad_list: std::ptr::null_mut(),
            ad_detail: std::ptr::null_mut(),

            path_combo_scope: std::ptr::null_mut(),
            path_btn_load: std::ptr::null_mut(),
            path_btn_backup: std::ptr::null_mut(),
            path_btn_open_bk: std::ptr::null_mut(),
            path_edit_sel: std::ptr::null_mut(),
            path_btn_apply_edit: std::ptr::null_mut(),
            path_btn_suggest: std::ptr::null_mut(),
            path_chk_sys: std::ptr::null_mut(),
            path_btn_merge: std::ptr::null_mut(),
            path_btn_undo: std::ptr::null_mut(),
            path_list: std::ptr::null_mut(),
            path_detail: std::ptr::null_mut(),

            footer_badge: std::ptr::null_mut(),
            footer_status: std::ptr::null_mut(),
            footer_progress: std::ptr::null_mut(),
            footer_btn_retry: std::ptr::null_mut(),
            footer_btn_toggle: std::ptr::null_mut(),
            footer_log: std::ptr::null_mut(),
        }
    }
}

pub unsafe fn build_controls(st: &mut AppUiState) {
    let p = st.hwnd;
    let f_body = st.font_body;
    let f_sec = st.font_section;
    let f_title = st.font_title;
    let f_small = st.font_small;
    let f_bold = st.font_bold;

    // Top Bar
    st.top_badge = create_ctrl(
        "BUTTON",
        "",
        BS_OWNERDRAW as u32,
        0,
        p,
        IDC_TOP_BADGE,
        f_bold,
    );
    st.lbl_sys = create_ctrl(
        "STATIC",
        "Đang kiểm tra máy...",
        0u32,
        0,
        p,
        IDC_LBL_SYS,
        f_body,
    );
    st.combo_lang = create_ctrl(
        "COMBOBOX",
        "",
        (CBS_DROPDOWNLIST as u32) | WS_TABSTOP,
        0,
        p,
        IDC_COMBO_LANG,
        f_body,
    );
    combo_add(st.combo_lang, "Tiếng Việt");
    combo_add(st.combo_lang, "English");
    combo_set_sel(st.combo_lang, 0);

    st.combo_mode = create_ctrl(
        "COMBOBOX",
        "",
        (CBS_DROPDOWNLIST as u32) | WS_TABSTOP,
        0,
        p,
        IDC_COMBO_MODE,
        f_body,
    );
    combo_add(st.combo_mode, "Chế độ: Windows");
    combo_add(st.combo_mode, "Chế độ: WinPE");
    combo_set_sel(st.combo_mode, 0);

    st.btn_admin = create_btn(
        st,
        IDC_BTN_ADMIN,
        BtnRole::Secondary,
        "Chạy quyền quản trị",
        f_body,
    );
    st.btn_open_output = create_btn(
        st,
        IDC_BTN_OPEN_OUTPUT,
        BtnRole::Secondary,
        "Mở thư mục",
        f_body,
    );
    EnableWindow(st.btn_open_output, 0);

    let tab_empty = to_wide_null("");
    st.tab_ctrl = CreateWindowExW(
        0,
        WC_TABCONTROLW,
        tab_empty.as_ptr(),
        WS_CHILD | WS_VISIBLE | WS_TABSTOP,
        0,
        0,
        100,
        100,
        p,
        IDC_TAB_MAIN as isize as HMENU,
        GetModuleHandleW(std::ptr::null()),
        std::ptr::null(),
    );
    SendMessageW(st.tab_ctrl, WM_SETFONT, f_bold as WPARAM, 1);
    for (i, t) in ["Tổng quan", "Driver", "Ứng dụng", "Dữ liệu app", "PATH"]
        .iter()
        .enumerate()
    {
        let mut w = to_wide_null(t);
        let item = TCITEMW {
            mask: TCIF_TEXT,
            dwState: 0,
            dwStateMask: 0,
            pszText: w.as_mut_ptr(),
            cchTextMax: w.len() as i32,
            iImage: 0,
            lParam: 0,
        };
        SendMessageW(st.tab_ctrl, TCM_INSERTITEMW, i, &item as *const _ as LPARAM);
    }

    // Tab 0 Home
    st.ov_title = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_TITLE, f_title);
    st.ov_subtitle = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_SUBTITLE, f_body);
    st.ov_home_bk_title = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_HOME_BK_TITLE, f_sec);
    st.ov_home_bk_desc = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_HOME_BK_DESC, f_body);
    st.ov_home_btn_backup = create_btn(
        st,
        IDC_OV_HOME_BTN_BACKUP,
        BtnRole::Primary,
        "Tạo bản sao lưu",
        f_bold,
    );
    st.ov_home_rs_title = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_HOME_RS_TITLE, f_sec);
    st.ov_home_rs_desc = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_HOME_RS_DESC, f_body);
    st.ov_home_btn_restore = create_btn(
        st,
        IDC_OV_HOME_BTN_RESTORE,
        BtnRole::Secondary,
        "Mở bản sao lưu",
        f_bold,
    );
    st.ov_home_pe_desc = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_HOME_PE_DESC, f_small);
    st.ov_home_btn_winpe = create_btn(
        st,
        IDC_OV_HOME_BTN_WINPE,
        BtnRole::Subtle,
        "Mở khu vực WinPE",
        f_body,
    );
    st.ov_home_state_note = create_ctrl(
        "STATIC",
        "Chưa mở bản sao lưu nào.",
        0u32,
        0,
        p,
        IDC_OV_HOME_STATE_NOTE,
        f_small,
    );
    for id in [
        IDC_OV_HOME_BK_TITLE,
        IDC_OV_HOME_BK_DESC,
        IDC_OV_HOME_BTN_BACKUP,
        IDC_OV_HOME_RS_TITLE,
        IDC_OV_HOME_RS_DESC,
        IDC_OV_HOME_BTN_RESTORE,
    ] {
        st.surface_ctrls.insert(id);
    }
    st.subtle_ctrls.insert(IDC_OV_HOME_PE_DESC);
    st.subtle_ctrls.insert(IDC_OV_HOME_BTN_WINPE);

    // Tab 0 Backup Wizard
    st.ov_step_bar = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_STEP_BAR, f_sec);
    st.ov_wz_step1_lbl = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_WZ_STEP1_LBL, f_sec);
    st.ov_wz_combo_drive = create_ctrl(
        "COMBOBOX",
        "",
        (CBS_DROPDOWNLIST as u32) | WS_TABSTOP,
        0,
        p,
        IDC_OV_WZ_COMBO_DRIVE,
        f_body,
    );
    st.ov_wz_edit_dest = create_ctrl(
        "EDIT",
        "",
        (ES_AUTOHSCROLL as u32) | WS_BORDER | WS_TABSTOP,
        0,
        p,
        IDC_OV_WZ_EDIT_DEST,
        f_body,
    );
    st.ov_wz_btn_pick_dest = create_btn(
        st,
        IDC_OV_WZ_BTN_PICK_DEST,
        BtnRole::Secondary,
        "Chọn thư mục USB...",
        f_body,
    );
    st.ov_wz_drive_help = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_WZ_DRIVE_HELP, f_small);
    st.ov_chk_drv = create_ctrl(
        "BUTTON",
        "",
        (BS_AUTOCHECKBOX as u32) | WS_TABSTOP,
        0,
        p,
        IDC_OV_CHK_DRV,
        f_body,
    );
    st.ov_chk_net = create_ctrl(
        "BUTTON",
        "",
        (BS_AUTOCHECKBOX as u32) | WS_TABSTOP,
        0,
        p,
        IDC_OV_CHK_NET,
        f_body,
    );
    st.ov_chk_apps = create_ctrl(
        "BUTTON",
        "",
        (BS_AUTOCHECKBOX as u32) | WS_TABSTOP,
        0,
        p,
        IDC_OV_CHK_APPS,
        f_body,
    );
    st.ov_chk_appdata = create_ctrl(
        "BUTTON",
        "",
        (BS_AUTOCHECKBOX as u32) | WS_TABSTOP,
        0,
        p,
        IDC_OV_CHK_APPDATA,
        f_body,
    );
    st.ov_chk_path = create_ctrl(
        "BUTTON",
        "",
        (BS_AUTOCHECKBOX as u32) | WS_TABSTOP,
        0,
        p,
        IDC_OV_CHK_PATH,
        f_body,
    );
    for h_chk in [
        st.ov_chk_drv,
        st.ov_chk_net,
        st.ov_chk_apps,
        st.ov_chk_appdata,
        st.ov_chk_path,
    ] {
        set_checked(h_chk, true);
    }
    st.ov_chk_vault = create_ctrl(
        "BUTTON",
        "Nâng cao: Gói mã hóa Wi-Fi && SSH (Argon2id + AES-256-GCM)",
        (BS_AUTOCHECKBOX as u32) | WS_TABSTOP,
        0,
        p,
        IDC_OV_CHK_VAULT,
        f_body,
    );
    set_checked(st.ov_chk_vault, false);
    st.ov_btn_cfg_vault = create_btn(
        st,
        IDC_OV_BTN_CFG_VAULT,
        BtnRole::Secondary,
        "Chọn mạng/tệp & Đặt mật khẩu...",
        f_body,
    );
    EnableWindow(st.ov_btn_cfg_vault, 0);
    st.ov_wz_content_help = create_ctrl(
        "STATIC",
        "Gợi ý: Nên giữ tất cả mục mặc định nếu sắp cài lại toàn bộ Windows.",
        0u32,
        0,
        p,
        IDC_OV_WZ_CONTENT_HELP,
        f_small,
    );
    st.ov_wz_review_edit = create_ctrl(
        "EDIT",
        "",
        ((ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32) | WS_VSCROLL | WS_BORDER,
        0,
        p,
        IDC_OV_WZ_REVIEW_EDIT,
        f_body,
    );
    st.ov_wz_btn_home = create_btn(
        st,
        IDC_OV_WZ_BTN_HOME,
        BtnRole::Secondary,
        "Về Tổng quan",
        f_body,
    );
    st.ov_wz_btn_back = create_btn(
        st,
        IDC_OV_WZ_BTN_BACK,
        BtnRole::Secondary,
        "Quay lại",
        f_body,
    );
    st.ov_wz_btn_next = create_btn(st, IDC_OV_WZ_BTN_NEXT, BtnRole::Primary, "Tiếp tục", f_bold);
    for id in [
        IDC_OV_WZ_STEP1_LBL,
        IDC_OV_WZ_BTN_PICK_DEST,
        IDC_OV_WZ_DRIVE_HELP,
        IDC_OV_CHK_DRV,
        IDC_OV_CHK_NET,
        IDC_OV_CHK_APPS,
        IDC_OV_CHK_APPDATA,
        IDC_OV_CHK_PATH,
        IDC_OV_CHK_VAULT,
        IDC_OV_WZ_CONTENT_HELP,
    ] {
        st.surface_ctrls.insert(id);
    }

    // Tab 0 Opened Backup
    st.ov_op_path_lbl = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_OP_PATH_LBL, f_sec);
    st.ov_op_btn_change = create_btn(
        st,
        IDC_OV_OP_BTN_CHANGE,
        BtnRole::Secondary,
        "Chọn bản khác...",
        f_body,
    );
    st.ov_op_btn_home = create_btn(
        st,
        IDC_OV_OP_BTN_HOME,
        BtnRole::Secondary,
        "Về Tổng quan",
        f_body,
    );
    st.ov_op_list = create_listview(p, IDC_OV_OP_LIST, true, f_body);
    lv_add_col(st.ov_op_list, 0, "Thành phần trong backup", 210);
    lv_add_col(st.ov_op_list, 1, "Số lượng", 100);
    lv_add_col(st.ov_op_list, 2, "Trạng thái", 140);
    lv_add_col(st.ov_op_list, 3, "Hướng dẫn khôi phục", 380);
    st.ov_op_help = create_ctrl(
        "STATIC",
        "Gợi ý thứ tự: Khôi phục Driver (nhất là mạng LAN/Wi-Fi) -> Cài Ứng dụng -> Khôi phục Dữ liệu app -> Hợp nhất PATH.",
        0u32,
        0,
        p,
        IDC_OV_OP_HELP,
        f_small,
    );
    st.ov_op_btn_start = create_btn(
        st,
        IDC_OV_OP_BTN_START,
        BtnRole::Primary,
        "Mở phần đầu tiên đã chọn",
        f_bold,
    );
    st.ov_op_btn_go_drv = create_btn(
        st,
        IDC_OV_OP_BTN_GO_DRV,
        BtnRole::Secondary,
        "Mở Driver",
        f_body,
    );
    st.ov_op_btn_go_app = create_btn(
        st,
        IDC_OV_OP_BTN_GO_APP,
        BtnRole::Secondary,
        "Mở Ứng dụng",
        f_body,
    );
    st.ov_op_btn_go_appdata = create_btn(
        st,
        IDC_OV_OP_BTN_GO_APPDATA,
        BtnRole::Secondary,
        "Mở Dữ liệu app",
        f_body,
    );
    st.ov_op_btn_go_path = create_btn(
        st,
        IDC_OV_OP_BTN_GO_PATH,
        BtnRole::Secondary,
        "Mở PATH",
        f_body,
    );
    st.ov_op_btn_open_vault = create_btn(
        st,
        IDC_OV_OP_BTN_OPEN_VAULT,
        BtnRole::Secondary,
        "Mở gói Wi-Fi / SSH...",
        f_body,
    );

    // Tab 0 WinPE
    st.ov_pe_alert = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_PE_ALERT, f_body);
    st.ov_pe_btn_drvload_empty = create_btn(
        st,
        IDC_OV_PE_BTN_DRVLOAD_EMPTY,
        BtnRole::Primary,
        "Nạp driver ổ đĩa",
        f_bold,
    );
    st.ov_pe_btn_rescan_empty = create_btn(
        st,
        IDC_OV_PE_BTN_RESCAN_EMPTY,
        BtnRole::Secondary,
        "Quét lại ổ đĩa",
        f_body,
    );
    for id in [
        IDC_OV_PE_ALERT,
        IDC_OV_PE_BTN_DRVLOAD_EMPTY,
        IDC_OV_PE_BTN_RESCAN_EMPTY,
    ] {
        st.warn_ctrls.insert(id);
    }

    st.ov_pe_lbl_part = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_PE_LBL_PART, f_body);
    st.ov_pe_combo_part = create_ctrl(
        "COMBOBOX",
        "",
        (CBS_DROPDOWNLIST as u32) | WS_TABSTOP,
        0,
        p,
        IDC_OV_PE_COMBO_PART,
        f_body,
    );
    st.ov_pe_btn_rescan = create_btn(
        st,
        IDC_OV_PE_BTN_RESCAN,
        BtnRole::Secondary,
        "Quét lại ổ đĩa",
        f_body,
    );
    st.ov_pe_lbl_profile = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_PE_LBL_PROFILE, f_body);
    st.ov_pe_combo_profile = create_ctrl(
        "COMBOBOX",
        "",
        (CBS_DROPDOWNLIST as u32) | WS_TABSTOP,
        0,
        p,
        IDC_OV_PE_COMBO_PROFILE,
        f_body,
    );
    st.ov_pe_lbl_usb = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_PE_LBL_USB, f_body);
    st.ov_pe_combo_usb = create_ctrl(
        "COMBOBOX",
        "",
        (CBS_DROPDOWNLIST as u32) | WS_TABSTOP,
        0,
        p,
        IDC_OV_PE_COMBO_USB,
        f_body,
    );
    st.ov_pe_btn_pick_usb = create_btn(
        st,
        IDC_OV_PE_BTN_PICK_USB,
        BtnRole::Secondary,
        "Chọn ổ USB...",
        f_body,
    );
    st.ov_pe_pair_banner = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_PE_PAIR_BANNER, f_bold);
    st.ov_pe_btn_exp_drv = create_btn(
        st,
        IDC_OV_PE_BTN_EXP_DRV,
        BtnRole::Primary,
        "Sao lưu driver từ bản Windows",
        f_bold,
    );
    st.ov_pe_btn_add_drv = create_btn(
        st,
        IDC_OV_PE_BTN_ADD_DRV,
        BtnRole::Secondary,
        "Thêm driver vào Windows trên ổ đĩa",
        f_body,
    );
    st.ov_pe_btn_exp_cfg = create_btn(
        st,
        IDC_OV_PE_BTN_EXP_CFG,
        BtnRole::Secondary,
        "Lấy DS app, Dữ liệu và PATH về USB",
        f_body,
    );
    st.ov_pe_btn_drvload = create_btn(
        st,
        IDC_OV_PE_BTN_DRVLOAD,
        BtnRole::Secondary,
        "Nạp driver cho phiên cứu hộ",
        f_body,
    );
    st.ov_pe_help = create_ctrl("STATIC", "", 0u32, 0, p, IDC_OV_PE_HELP, f_small);
    st.ov_pe_btn_back_win = create_btn(
        st,
        IDC_OV_PE_BTN_BACK_WIN,
        BtnRole::Subtle,
        "Chuyển về chế độ Windows",
        f_body,
    );
    for id in [
        IDC_OV_PE_LBL_PART,
        IDC_OV_PE_BTN_RESCAN,
        IDC_OV_PE_LBL_PROFILE,
        IDC_OV_PE_LBL_USB,
        IDC_OV_PE_BTN_PICK_USB,
        IDC_OV_PE_PAIR_BANNER,
        IDC_OV_PE_BTN_EXP_DRV,
        IDC_OV_PE_BTN_ADD_DRV,
        IDC_OV_PE_BTN_EXP_CFG,
        IDC_OV_PE_BTN_DRVLOAD,
        IDC_OV_PE_HELP,
    ] {
        st.surface_ctrls.insert(id);
    }

    // Tab 1 Drivers
    st.drv_edit_search = create_ctrl(
        "EDIT",
        "",
        (ES_AUTOHSCROLL as u32) | WS_BORDER | WS_TABSTOP,
        0,
        p,
        IDC_DRV_EDIT_SEARCH,
        f_body,
    );
    st.drv_combo_filter = create_ctrl(
        "COMBOBOX",
        "",
        (CBS_DROPDOWNLIST as u32) | WS_TABSTOP,
        0,
        p,
        IDC_DRV_COMBO_FILTER,
        f_body,
    );
    combo_set_sel(st.drv_combo_filter, 0);
    st.drv_combo_scope = create_ctrl(
        "COMBOBOX",
        "",
        (CBS_DROPDOWNLIST as u32) | WS_TABSTOP,
        0,
        p,
        IDC_DRV_COMBO_SCOPE,
        f_body,
    );
    combo_set_sel(st.drv_combo_scope, 0);
    st.drv_lbl_sel_count = create_ctrl(
        "STATIC",
        "Đã chọn: 0 gói INF",
        SS_NOPREFIX_U,
        0,
        p,
        IDC_DRV_LBL_SEL_COUNT,
        f_bold,
    );
    st.drv_btn_scan = create_btn(st, IDC_DRV_BTN_SCAN, BtnRole::Secondary, "Quét lại", f_body);
    st.drv_btn_sel_all = create_btn(
        st,
        IDC_DRV_BTN_SEL_ALL,
        BtnRole::Secondary,
        "Chọn tất cả đang hiển thị",
        f_body,
    );
    st.drv_btn_unsel = create_btn(st, IDC_DRV_BTN_UNSEL, BtnRole::Secondary, "Bỏ chọn", f_body);
    st.drv_btn_bk_sel = create_btn(
        st,
        IDC_DRV_BTN_BACKUP_SEL,
        BtnRole::Primary,
        "Xem trước & Sao lưu...",
        f_bold,
    );
    st.drv_btn_restore = create_btn(
        st,
        IDC_DRV_BTN_RESTORE,
        BtnRole::Secondary,
        "Cài driver từ thư mục",
        f_body,
    );
    st.drv_btn_usb_rep = create_btn(
        st,
        IDC_DRV_BTN_USB_REPORT,
        BtnRole::Secondary,
        "Lưu thông tin ra USB",
        f_body,
    );
    st.drv_btn_catalog = create_btn(
        st,
        IDC_DRV_BTN_CATALOG,
        BtnRole::Secondary,
        "Tìm trên Microsoft",
        f_body,
    );
    st.drv_btn_drvload = create_btn(
        st,
        IDC_DRV_BTN_DRVLOAD,
        BtnRole::Secondary,
        "Nạp vào phiên cứu hộ",
        f_body,
    );
    st.drv_btn_sdio = create_btn(
        st,
        IDC_DRV_BTN_SDIO,
        BtnRole::Secondary,
        "Mở SDIO ngoại tuyến (USB)",
        f_body,
    );
    st.drv_list = create_listview(p, IDC_DRV_LIST, true, f_body);
    lv_add_col(st.drv_list, 0, "Thiết bị / Gói driver", 300);
    lv_add_col(st.drv_list, 1, "INF / Tệp gốc", 190);
    lv_add_col(st.drv_list, 2, "Phiên bản & Nhà cung cấp", 190);
    lv_add_col(st.drv_list, 3, "Trạng thái / Nhóm", 180);
    st.drv_detail = create_ctrl(
        "EDIT",
        "Chọn một thiết bị trong bảng để xem mã Hardware ID và liên kết tải từ hãng/Microsoft.",
        ((ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32) | WS_VSCROLL | WS_BORDER,
        0,
        p,
        IDC_DRV_DETAIL,
        f_body,
    );

    // Tab 2 Apps
    st.app_edit_search = create_ctrl(
        "EDIT",
        "",
        (ES_AUTOHSCROLL as u32) | WS_BORDER | WS_TABSTOP,
        0,
        p,
        IDC_APP_EDIT_SEARCH,
        f_body,
    );
    st.app_combo_src = create_ctrl(
        "COMBOBOX",
        "",
        (CBS_DROPDOWNLIST as u32) | WS_TABSTOP,
        0,
        p,
        IDC_APP_COMBO_SRC,
        f_body,
    );
    for s_item in ["Mọi nguồn", "winget", "scoop", "registry", "msstore"] {
        combo_add(st.app_combo_src, s_item);
    }
    combo_set_sel(st.app_combo_src, 0);
    st.app_combo_status = create_ctrl(
        "COMBOBOX",
        "",
        (CBS_DROPDOWNLIST as u32) | WS_TABSTOP,
        0,
        p,
        IDC_APP_COMBO_STATUS,
        f_body,
    );
    for st_item in [
        "Mọi trạng thái",
        "Đã cài",
        "Chưa cài",
        "Khác phiên bản",
        "Chưa xác minh",
    ] {
        combo_add(st.app_combo_status, st_item);
    }
    combo_set_sel(st.app_combo_status, 0);
    st.app_btn_load = create_btn(
        st,
        IDC_APP_BTN_LOAD,
        BtnRole::Secondary,
        "Quét app trên máy",
        f_body,
    );
    st.app_btn_open_bk = create_btn(
        st,
        IDC_APP_BTN_OPEN_BK,
        BtnRole::Secondary,
        "Mở danh sách backup",
        f_body,
    );
    st.app_btn_save = create_btn(
        st,
        IDC_APP_BTN_SAVE,
        BtnRole::Secondary,
        "Lưu danh sách",
        f_body,
    );
    st.app_btn_sel_all = create_btn(
        st,
        IDC_APP_BTN_SEL_ALL,
        BtnRole::Secondary,
        "Chọn tất cả",
        f_body,
    );
    st.app_btn_unsel = create_btn(st, IDC_APP_BTN_UNSEL, BtnRole::Secondary, "Bỏ chọn", f_body);
    st.app_btn_restore = create_btn(
        st,
        IDC_APP_BTN_RESTORE,
        BtnRole::Primary,
        "Cài các ứng dụng đã chọn",
        f_bold,
    );
    st.app_btn_check_cli = create_btn(
        st,
        IDC_APP_BTN_CHECK_CLI,
        BtnRole::Secondary,
        "Kiểm tra lệnh CLI",
        f_body,
    );
    st.app_btn_fix_cli = create_btn(
        st,
        IDC_APP_BTN_FIX_CLI,
        BtnRole::Secondary,
        "Cập nhật PATH cho lệnh",
        f_body,
    );

    st.app_lbl_online = create_ctrl("STATIC", "", 0u32, 0, p, IDC_APP_LBL_ONLINE, f_small);
    st.app_edit_scoop_q = create_ctrl(
        "EDIT",
        "",
        (ES_AUTOHSCROLL as u32) | WS_BORDER | WS_TABSTOP,
        0,
        p,
        IDC_APP_EDIT_SCOOP_Q,
        f_body,
    );
    st.app_btn_scoop_search = create_btn(
        st,
        IDC_APP_BTN_SCOOP_SEARCH,
        BtnRole::Secondary,
        "Tìm kho gói",
        f_body,
    );
    st.app_combo_scoop_pick = create_ctrl(
        "COMBOBOX",
        "",
        (CBS_DROPDOWNLIST as u32) | WS_TABSTOP,
        0,
        p,
        IDC_APP_COMBO_SCOOP_PICK,
        f_body,
    );
    combo_add(st.app_combo_scoop_pick, "Bấm Tìm kho gói...");
    combo_set_sel(st.app_combo_scoop_pick, 0);
    st.app_btn_scoop_dl = create_btn(
        st,
        IDC_APP_BTN_SCOOP_DL,
        BtnRole::Secondary,
        "Tải bộ cài về USB",
        f_body,
    );

    st.app_lbl_dl_dir = create_ctrl(
        "STATIC",
        "Thư mục chứa bộ cài: —",
        0u32,
        0,
        p,
        IDC_APP_LBL_DL_DIR,
        f_small,
    );
    st.app_edit_inst_dir = create_ctrl(
        "EDIT",
        "",
        (ES_AUTOHSCROLL as u32) | WS_BORDER | WS_TABSTOP,
        0,
        p,
        IDC_APP_EDIT_INSTALL_DIR,
        f_body,
    );
    st.app_btn_pick_inst = create_btn(
        st,
        IDC_APP_BTN_PICK_INST_DIR,
        BtnRole::Secondary,
        "Nơi cài đặt...",
        f_body,
    );
    EnableWindow(st.app_btn_pick_inst, 0);

    st.app_list = create_listview(p, IDC_APP_LIST, true, f_body);
    lv_add_col(st.app_list, 0, "Ứng dụng", 210);
    lv_add_col(st.app_list, 1, "Mã / ID", 190);
    lv_add_col(st.app_list, 2, "Phiên bản", 140);
    lv_add_col(st.app_list, 3, "Nguồn", 80);
    lv_add_col(st.app_list, 4, "Trạng thái", 120);
    lv_add_col(st.app_list, 5, "Bộ cài ngoại tuyến / Ghi chú", 260);
    st.app_detail = create_ctrl(
        "EDIT",
        "Chi tiết gói cài đặt và trạng thái lệnh dòng lệnh (CLI).",
        ((ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32) | WS_VSCROLL | WS_BORDER,
        0,
        p,
        IDC_APP_DETAIL,
        f_body,
    );

    // Tab 3 App Data
    st.ad_btn_backup = create_btn(
        st,
        IDC_AD_BTN_BACKUP,
        BtnRole::Primary,
        "Sao lưu ra USB",
        f_bold,
    );
    st.ad_btn_scan_live = create_btn(
        st,
        IDC_AD_BTN_SCAN_LIVE,
        BtnRole::Secondary,
        "Quét máy hiện tại",
        f_body,
    );
    st.ad_btn_scan_winpe = create_btn(
        st,
        IDC_AD_BTN_SCAN_WINPE,
        BtnRole::Secondary,
        "Quét từ hồ sơ WinPE",
        f_body,
    );
    st.ad_btn_add_file = create_btn(
        st,
        IDC_AD_BTN_ADD_FILE,
        BtnRole::Secondary,
        "Thêm tệp / tài liệu",
        f_body,
    );
    st.ad_btn_add_folder = create_btn(
        st,
        IDC_AD_BTN_ADD_FOLDER,
        BtnRole::Secondary,
        "Thêm thư mục",
        f_body,
    );
    st.ad_btn_open_manifest = create_btn(
        st,
        IDC_AD_BTN_OPEN_MANIFEST,
        BtnRole::Secondary,
        "Mở backup dữ liệu app",
        f_body,
    );
    st.ad_btn_restore = create_btn(
        st,
        IDC_AD_BTN_RESTORE,
        BtnRole::Secondary,
        "Khôi phục vào máy đích",
        f_body,
    );
    st.ad_btn_add_zalo = create_btn(
        st,
        IDC_AD_BTN_ADD_ZALO,
        BtnRole::Secondary,
        "Thêm ZaloData",
        f_body,
    );
    st.ad_btn_vault = create_btn(
        st,
        IDC_AD_BTN_VAULT,
        BtnRole::Secondary,
        "Gói mã hóa Wi-Fi / SSH",
        f_body,
    );
    st.ad_btn_sel_all = create_btn(
        st,
        IDC_AD_BTN_SEL_ALL,
        BtnRole::Secondary,
        "Chọn tất cả",
        f_body,
    );
    st.ad_btn_unsel = create_btn(st, IDC_AD_BTN_UNSEL, BtnRole::Secondary, "Bỏ chọn", f_body);
    st.ad_list = create_listview(p, IDC_AD_LIST, true, f_body);
    lv_add_col(st.ad_list, 0, "Tên mục", 200);
    lv_add_col(st.ad_list, 1, "Phân loại", 110);
    lv_add_col(st.ad_list, 2, "Nguồn / Thống kê", 280);
    lv_add_col(st.ad_list, 3, "Vị trí trong hồ sơ", 250);
    lv_add_col(st.ad_list, 4, "Trạng thái", 150);
    st.ad_detail = create_ctrl(
        "EDIT",
        "Chọn mục cấu hình hoặc thêm bản xuất ChatGPT/Claude, tài liệu công việc để sao lưu an toàn sang USB.",
        ((ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32) | WS_VSCROLL | WS_BORDER,
        0,
        p,
        IDC_AD_DETAIL,
        f_body,
    );

    // Tab 4 PATH
    st.path_combo_scope = create_ctrl(
        "COMBOBOX",
        "",
        (CBS_DROPDOWNLIST as u32) | WS_TABSTOP,
        0,
        p,
        IDC_PATH_COMBO_SCOPE,
        f_body,
    );
    combo_add(st.path_combo_scope, "PATH người dùng (HKCU)");
    combo_add(st.path_combo_scope, "PATH hệ thống (HKLM)");
    combo_set_sel(st.path_combo_scope, 0);
    st.path_btn_load = create_btn(
        st,
        IDC_PATH_BTN_LOAD,
        BtnRole::Secondary,
        "Đọc PATH hiện tại",
        f_body,
    );
    st.path_btn_backup = create_btn(
        st,
        IDC_PATH_BTN_BACKUP,
        BtnRole::Secondary,
        "Sao lưu PATH",
        f_body,
    );
    st.path_btn_open_bk = create_btn(
        st,
        IDC_PATH_BTN_OPEN_BK,
        BtnRole::Secondary,
        "Mở file PATH",
        f_body,
    );
    st.path_edit_sel = create_ctrl(
        "EDIT",
        "",
        (ES_AUTOHSCROLL as u32) | WS_BORDER | WS_TABSTOP,
        0,
        p,
        IDC_PATH_EDIT_SELECTED,
        f_body,
    );
    st.path_btn_apply_edit = create_btn(
        st,
        IDC_PATH_BTN_APPLY_EDIT,
        BtnRole::Secondary,
        "Cập nhật mục chọn",
        f_body,
    );
    st.path_btn_suggest = create_btn(
        st,
        IDC_PATH_BTN_SUGGEST,
        BtnRole::Secondary,
        "Dùng gợi ý",
        f_body,
    );
    st.path_chk_sys = create_ctrl(
        "BUTTON",
        "",
        (BS_AUTOCHECKBOX as u32) | WS_TABSTOP,
        0,
        p,
        IDC_PATH_CHK_SYS_CONFIRM,
        f_body,
    );
    st.path_btn_merge = create_btn(
        st,
        IDC_PATH_BTN_MERGE,
        BtnRole::Primary,
        "Thêm các mục đã chọn",
        f_bold,
    );
    st.path_btn_undo = create_btn(
        st,
        IDC_PATH_BTN_UNDO,
        BtnRole::Secondary,
        "Hoàn tác User PATH",
        f_body,
    );
    st.path_list = create_listview(p, IDC_PATH_LIST, true, f_body);
    lv_add_col(st.path_list, 0, "#", 40);
    lv_add_col(st.path_list, 1, "Đường dẫn gốc", 260);
    lv_add_col(st.path_list, 2, "Mở rộng trên máy", 240);
    lv_add_col(st.path_list, 3, "Trạng thái", 130);
    lv_add_col(st.path_list, 4, "Ghi chú", 280);
    st.path_detail = create_ctrl(
        "EDIT",
        "Bấm 'Đọc PATH hiện tại' hoặc mở tệp path-backup.json từ USB để xem trước thay đổi.",
        ((ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32) | WS_VSCROLL | WS_BORDER,
        0,
        p,
        IDC_PATH_DETAIL,
        f_body,
    );

    // Footer
    st.footer_badge = create_ctrl(
        "BUTTON",
        "",
        BS_OWNERDRAW as u32,
        0,
        p,
        IDC_FOOTER_BADGE,
        f_bold,
    );
    st.footer_status = create_ctrl("STATIC", "Sẵn sàng.", 0u32, 0, p, IDC_FOOTER_STATUS, f_body);
    let empty = to_wide_null("");
    st.footer_progress = CreateWindowExW(
        0,
        PROGRESS_CLASSW,
        empty.as_ptr(),
        WS_CHILD | WS_VISIBLE,
        0,
        0,
        100,
        16,
        p,
        IDC_FOOTER_PROGRESS as isize as HMENU,
        GetModuleHandleW(std::ptr::null()),
        std::ptr::null(),
    );
    st.footer_btn_retry = create_btn(
        st,
        IDC_FOOTER_BTN_RETRY,
        BtnRole::Primary,
        "Thử lại",
        f_bold,
    );
    ShowWindow(st.footer_btn_retry, SW_HIDE);
    st.footer_btn_toggle = create_btn(
        st,
        IDC_FOOTER_BTN_TOGGLE,
        BtnRole::Secondary,
        "Xem chi tiết (+)",
        f_body,
    );
    st.footer_log = create_ctrl(
        "EDIT",
        "",
        ((ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32) | WS_VSCROLL | WS_BORDER,
        0,
        p,
        IDC_FOOTER_LOG,
        f_small,
    );
    ShowWindow(st.footer_log, SW_HIDE);
}
