use super::*;

pub struct AppUiState {
    pub hwnd: HWND,
    pub dpi_override: Option<i32>,
    pub font_body: HFONT,
    pub font_bold: HFONT,
    pub font_section: HFONT,
    pub font_title: HFONT,
    pub font_small: HFONT,
    pub br_window: HBRUSH,
    pub br_surface: HBRUSH,
    pub br_subtle: HBRUSH,
    pub br_warn: HBRUSH,
    pub br_info: HBRUSH,
    pub br_err: HBRUSH,
    pub cards: Vec<CardBox>,
    pub surface_ctrls: HashSet<i32>,
    pub subtle_ctrls: HashSet<i32>,
    pub warn_ctrls: HashSet<i32>,
    pub info_ctrls: HashSet<i32>,
    pub btn_roles: HashMap<i32, BtnRole>,
    pub btn_titles: HashMap<i32, String>,

    pub logger: Arc<AppLogger>,
    pub tx: mpsc::Sender<WorkerEvent>,
    pub rx: mpsc::Receiver<WorkerEvent>,
    pub lang: Lang,
    pub active_tab: usize,
    pub force_winpe_view: bool,
    pub ov_view: OverviewView,
    pub log_expanded: bool,
    pub last_retry: Option<RetryAction>,
    pub status_tone: StatusTone,
    pub top_badge_tone: StatusTone,
    pub top_badge_text: String,
    pub footer_badge_text: String,

    pub system_info: Option<SystemInfo>,
    pub partitions: Vec<WindowsPartitionInfo>,
    pub storage_drives: Vec<StorageDriveInfo>,
    pub bundle_inspect: Option<BundleInspectResult>,
    pub opened_restore_picks: [bool; 6],
    pub chk_vault: bool,
    pub usb_candidates: Vec<RescueUsbCandidate>,
    pub recent_usb: Option<RecentUsbSelection>,
    pub storage_f6_dir: Option<PathBuf>,
    pub sdio_exe_path: Option<PathBuf>,
    pub selected_wifi_profiles: Vec<WifiProfileCandidate>,
    pub selected_ssh_files: Vec<SshFileCandidate>,
    pub sample_wifi_profiles: Option<Vec<WifiProfileCandidate>>,
    pub sample_ssh_files: Option<Vec<SshFileCandidate>>,
    pub vault_password: Option<Zeroizing<String>>,
    pub output_dir: String,
    pub winpe_usb_dir: String,
    pub backup_dest_dir: String,
    pub chk_state: [bool; 5],

    pub drivers: Vec<DriverDeviceItem>,
    pub driver_packages: Vec<DriverPackageEntry>,
    pub driver_rows: Vec<DriverRowItem>,
    pub visible_driver_indices: Vec<usize>,
    pub selected_driver_infs: HashSet<String>,
    pub focused_driver_idx: Option<usize>,

    pub apps: Vec<AppEntry>,
    pub visible_app_indices: Vec<usize>,
    pub selected_app_ids: HashSet<String>,
    pub apps_manifest_path: Option<String>,
    pub app_download_dir: String,
    pub scoop_results: Vec<ScoopSearchEntry>,
    pub last_cli_checks: Vec<CliPathCheckItem>,

    pub ad_mode_restore: bool,
    pub ad_candidates: Vec<AppDataSourceCandidate>,
    pub ad_checked_candidates: HashSet<String>,
    pub ad_restore_items: Vec<AppDataRestorePreviewItem>,
    pub ad_checked_restore: HashSet<String>,
    pub ad_source_username: String,
    pub ad_source_partition: String,
    pub ad_manifest: Option<AppDataManifest>,

    pub path_scope: PathScope,
    pub current_path_snap: Option<PathBackupSnapshot>,
    pub loaded_path_backup: Option<PathBackupSnapshot>,
    pub path_preview: Option<PathPreviewResult>,
    pub path_edited_entries: Vec<String>,
    pub path_checked: Vec<bool>,
    pub last_undo_path: Option<String>,
    pub is_populating: bool,

    // Top
    pub top_badge: HWND,
    pub lbl_sys: HWND,
    pub combo_lang: HWND,
    pub combo_mode: HWND,
    pub btn_admin: HWND,
    pub btn_open_output: HWND,
    pub tab_ctrl: HWND,

    // Tab 0 Home
    pub ov_title: HWND,
    pub ov_subtitle: HWND,
    pub ov_home_bk_title: HWND,
    pub ov_home_bk_desc: HWND,
    pub ov_home_btn_backup: HWND,
    pub ov_home_rs_title: HWND,
    pub ov_home_rs_desc: HWND,
    pub ov_home_btn_restore: HWND,
    pub ov_home_pe_desc: HWND,
    pub ov_home_btn_winpe: HWND,
    pub ov_home_state_note: HWND,

    // Tab 0 Backup Wizard
    pub ov_step_bar: HWND,
    pub ov_wz_step1_lbl: HWND,
    pub ov_wz_combo_drive: HWND,
    pub ov_wz_edit_dest: HWND,
    pub ov_wz_btn_pick_dest: HWND,
    pub ov_wz_drive_help: HWND,
    pub ov_chk_drv: HWND,
    pub ov_chk_net: HWND,
    pub ov_chk_apps: HWND,
    pub ov_chk_appdata: HWND,
    pub ov_chk_path: HWND,
    pub ov_chk_vault: HWND,
    pub ov_btn_cfg_vault: HWND,
    pub ov_wz_content_help: HWND,
    pub ov_wz_review_edit: HWND,
    pub ov_wz_btn_back: HWND,
    pub ov_wz_btn_next: HWND,
    pub ov_wz_btn_home: HWND,

    // Tab 0 Opened Backup
    pub ov_op_path_lbl: HWND,
    pub ov_op_btn_change: HWND,
    pub ov_op_btn_home: HWND,
    pub ov_op_list: HWND,
    pub ov_op_help: HWND,
    pub ov_op_btn_start: HWND,
    pub ov_op_btn_go_drv: HWND,
    pub ov_op_btn_go_app: HWND,
    pub ov_op_btn_go_appdata: HWND,
    pub ov_op_btn_go_path: HWND,
    pub ov_op_btn_open_vault: HWND,

    // Tab 0 WinPE
    pub ov_pe_alert: HWND,
    pub ov_pe_btn_rescan_empty: HWND,
    pub ov_pe_btn_drvload_empty: HWND,
    pub ov_pe_lbl_part: HWND,
    pub ov_pe_combo_part: HWND,
    pub ov_pe_btn_rescan: HWND,
    pub ov_pe_lbl_profile: HWND,
    pub ov_pe_combo_profile: HWND,
    pub ov_pe_lbl_usb: HWND,
    pub ov_pe_combo_usb: HWND,
    pub ov_pe_btn_pick_usb: HWND,
    pub ov_pe_pair_banner: HWND,
    pub ov_pe_btn_exp_drv: HWND,
    pub ov_pe_btn_add_drv: HWND,
    pub ov_pe_btn_exp_cfg: HWND,
    pub ov_pe_btn_drvload: HWND,
    pub ov_pe_help: HWND,
    pub ov_pe_btn_back_win: HWND,

    // Tab 1 Drivers
    pub drv_edit_search: HWND,
    pub drv_combo_filter: HWND,
    pub drv_combo_scope: HWND,
    pub drv_btn_scan: HWND,
    pub drv_btn_sel_all: HWND,
    pub drv_btn_unsel: HWND,
    pub drv_lbl_sel_count: HWND,
    pub drv_btn_restore: HWND,
    pub drv_btn_bk_sel: HWND,
    pub drv_btn_usb_rep: HWND,
    pub drv_btn_catalog: HWND,
    pub drv_btn_drvload: HWND,
    pub drv_btn_sdio: HWND,
    pub drv_list: HWND,
    pub drv_detail: HWND,

    // Tab 2 Apps
    pub app_edit_search: HWND,
    pub app_combo_src: HWND,
    pub app_combo_status: HWND,
    pub app_btn_load: HWND,
    pub app_btn_open_bk: HWND,
    pub app_btn_save: HWND,
    pub app_btn_sel_all: HWND,
    pub app_btn_unsel: HWND,
    pub app_lbl_online: HWND,
    pub app_edit_scoop_q: HWND,
    pub app_btn_scoop_search: HWND,
    pub app_combo_scoop_pick: HWND,
    pub app_btn_scoop_dl: HWND,
    pub app_lbl_dl_dir: HWND,
    pub app_edit_inst_dir: HWND,
    pub app_btn_pick_inst: HWND,
    pub app_btn_restore: HWND,
    pub app_btn_check_cli: HWND,
    pub app_btn_fix_cli: HWND,
    pub app_list: HWND,
    pub app_detail: HWND,

    // Tab 3 App Data
    pub ad_btn_scan_live: HWND,
    pub ad_btn_scan_winpe: HWND,
    pub ad_btn_add_file: HWND,
    pub ad_btn_add_folder: HWND,
    pub ad_btn_open_manifest: HWND,
    pub ad_btn_sel_all: HWND,
    pub ad_btn_unsel: HWND,
    pub ad_btn_backup: HWND,
    pub ad_btn_restore: HWND,
    pub ad_btn_add_zalo: HWND,
    pub ad_btn_vault: HWND,
    pub ad_list: HWND,
    pub ad_detail: HWND,

    // Tab 4 PATH
    pub path_combo_scope: HWND,
    pub path_btn_load: HWND,
    pub path_btn_backup: HWND,
    pub path_btn_open_bk: HWND,
    pub path_edit_sel: HWND,
    pub path_btn_apply_edit: HWND,
    pub path_btn_suggest: HWND,
    pub path_chk_sys: HWND,
    pub path_btn_merge: HWND,
    pub path_btn_undo: HWND,
    pub path_list: HWND,
    pub path_detail: HWND,

    // Footer
    pub footer_badge: HWND,
    pub footer_status: HWND,
    pub footer_progress: HWND,
    pub footer_btn_retry: HWND,
    pub footer_btn_toggle: HWND,
    pub footer_log: HWND,
}

impl AppUiState {
    pub fn effective_dpi(&self) -> i32 {
        if let Some(d) = self.dpi_override {
            d
        } else {
            unsafe { GetDpiForWindow(self.hwnd).max(96) as i32 }
        }
    }

    pub fn s(&self, v: i32) -> i32 {
        (v * self.effective_dpi()) / 96
    }

    pub unsafe fn set_btn_text(&mut self, id: i32, hwnd: HWND, text: &str) {
        self.btn_titles.insert(id, text.to_string());
        set_text(hwnd, text);
        InvalidateRect(hwnd, std::ptr::null(), 1);
    }

    pub fn spawn_task<F>(&self, task: F)
    where
        F: FnOnce(mpsc::Sender<WorkerEvent>, Arc<AppLogger>) + Send + 'static,
    {
        let tx = self.tx.clone();
        let logger = self.logger.clone();
        let hwnd_num = self.hwnd as isize;
        std::thread::spawn(move || {
            task(tx.clone(), logger);
            unsafe {
                PostMessageW(hwnd_num as HWND, WM_APP_EVENT, 0, 0);
            }
        });
    }

    pub fn tr<'a>(&self, vi: &'a str, en: &'a str) -> &'a str {
        match self.lang {
            Lang::Vi => vi,
            Lang::En => en,
        }
    }

    pub fn is_winpe_view(&self) -> bool {
        self.force_winpe_view
            || self
                .system_info
                .as_ref()
                .map(|s| s.is_winpe)
                .unwrap_or(false)
    }

    pub fn set_output_dir(&mut self, dir: String) {
        self.output_dir = dir;
        unsafe {
            EnableWindow(
                self.btn_open_output,
                if self.output_dir.is_empty() { 0 } else { 1 },
            );
        }
    }

    pub unsafe fn set_status(
        &mut self,
        tone: StatusTone,
        text: &str,
        pct: Option<u8>,
        retry: Option<RetryAction>,
    ) {
        self.status_tone = tone;
        self.last_retry = retry;
        self.footer_badge_text = match tone {
            StatusTone::Ready => self.tr("Sẵn sàng", "Ready").to_string(),
            StatusTone::Info => self.tr("Đang chạy", "Running").to_string(),
            StatusTone::Warn => self.tr("Lưu ý", "Notice").to_string(),
            StatusTone::Error => self.tr("Lỗi", "Error").to_string(),
        };
        set_text(self.footer_status, text);
        if let Some(p) = pct {
            SendMessageW(self.footer_progress, PBM_SETPOS, p.min(100) as WPARAM, 0);
        }
        ShowWindow(
            self.footer_btn_retry,
            if self.last_retry.is_some() {
                SW_SHOW
            } else {
                SW_HIDE
            },
        );
        InvalidateRect(self.footer_badge, std::ptr::null(), 1);
        self.layout();
    }

    pub unsafe fn btn_needed_w(&self, text: &str, bold: bool, pad_x: i32, min_w: i32) -> i32 {
        let f = if bold { self.font_bold } else { self.font_body };
        let (tw, _) = measure_text_px(self.hwnd, f, text);
        (tw + self.s(pad_x * 2)).max(self.s(min_w))
    }

    pub unsafe fn combo_needed_w(&self, items: &[&str], min_w: i32) -> i32 {
        let mut max_tw = 0i32;
        for &txt in items {
            let (tw, _) = measure_text_px(self.hwnd, self.font_body, txt);
            if tw > max_tw {
                max_tw = tw;
            }
        }
        (max_tw + self.s(36)).max(self.s(min_w))
    }

    pub unsafe fn resize_listview_cols(&self, hwnd: HWND, list_w: i32, cols: &[(i32, i32)]) {
        let avail = (list_w - self.s(22)).max(160);
        let total_weight: i32 = cols.iter().map(|&(w, _)| w).sum::<i32>().max(1);
        let mut used = 0i32;
        for (idx, &(weight, min_dp)) in cols.iter().enumerate() {
            let cw = if idx + 1 == cols.len() {
                (avail - used).max(self.s(min_dp).min(avail))
            } else {
                let raw = (avail * weight) / total_weight;
                let col_w = raw.max(self.s(min_dp).min(avail / 2));
                used += col_w;
                col_w
            };
            lv_set_col_w(hwnd, idx as i32, cw);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub unsafe fn flow_widgets(
        &self,
        start_x: i32,
        start_y: i32,
        max_w: i32,
        row_h: i32,
        gap_x: i32,
        gap_y: i32,
        items: &[(HWND, i32, i32)],
    ) -> i32 {
        let mut x = start_x;
        let mut y = start_y;
        for &(hwnd, raw_w, win_h) in items {
            let w = raw_w.min(max_w);
            if x > start_x && x + w > start_x + max_w {
                x = start_x;
                y += row_h + gap_y;
            }
            MoveWindow(hwnd, x, y, w, win_h, 1);
            x += w + gap_x;
        }
        y + row_h
    }

    #[allow(clippy::too_many_arguments)]
    pub unsafe fn flow_row(
        &self,
        start_x: i32,
        start_y: i32,
        max_w: i32,
        row_h: i32,
        gap_x: i32,
        gap_y: i32,
        items: &[(HWND, i32, bool)],
    ) -> i32 {
        let mut x = start_x;
        let mut y = start_y;
        for (hwnd, ctrl_id, is_bold) in items {
            let text = self
                .btn_titles
                .get(ctrl_id)
                .cloned()
                .unwrap_or_else(|| get_text(*hwnd));
            let w = self.btn_needed_w(&text, *is_bold, 9, 56).min(max_w);
            if x > start_x && x + w > start_x + max_w {
                x = start_x;
                y += row_h + gap_y;
            }
            MoveWindow(*hwnd, x, y, w, row_h, 1);
            x += w + gap_x;
        }
        y + row_h
    }

    pub unsafe fn sync_wizard_checks_from_dom(&mut self) {
        self.chk_state = [
            is_checked(self.ov_chk_drv),
            is_checked(self.ov_chk_net),
            is_checked(self.ov_chk_apps),
            is_checked(self.ov_chk_appdata),
            is_checked(self.ov_chk_path),
        ];
        self.chk_vault = is_checked(self.ov_chk_vault);
        EnableWindow(self.ov_btn_cfg_vault, if self.chk_vault { 1 } else { 0 });
    }

    pub unsafe fn sync_dom_from_wizard_checks(&self) {
        set_checked(self.ov_chk_drv, self.chk_state[0]);
        set_checked(self.ov_chk_net, self.chk_state[1]);
        set_checked(self.ov_chk_apps, self.chk_state[2]);
        set_checked(self.ov_chk_appdata, self.chk_state[3]);
        set_checked(self.ov_chk_path, self.chk_state[4]);
        set_checked(self.ov_chk_vault, self.chk_vault);
        EnableWindow(self.ov_btn_cfg_vault, if self.chk_vault { 1 } else { 0 });
    }

    pub fn compute_list_detail_split(
        top_y: i32,
        bottom_y: i32,
        vgap: i32,
        pref_det: i32,
        min_det: i32,
    ) -> (i32, i32) {
        let rem = (bottom_y - top_y).max(20);
        let target_det = pref_det.min((rem * 36 / 100).max(min_det));
        let mut list_h = (rem - target_det - vgap).max(rem * 55 / 100).max(20);
        if list_h > rem {
            list_h = rem;
        }
        let det_h = (rem - list_h - vgap).max(0);
        (list_h, det_h)
    }

    pub unsafe fn append_log_line(&self, line: &str) {
        let len = GetWindowTextLengthW(self.footer_log);
        SendMessageW(self.footer_log, EM_SETSEL, len as WPARAM, len as LPARAM);
        let w = to_wide_null(&format!("{line}\r\n"));
        SendMessageW(self.footer_log, EM_REPLACESEL, 0, w.as_ptr() as LPARAM);
    }

    pub unsafe fn rebuild_fonts(&mut self, dpi: i32) {
        let new_body = create_ui_font(dpi, 10, 400);
        let new_bold = create_ui_font(dpi, 10, 600);
        let new_section = create_ui_font(dpi, 11, 600);
        let new_title = create_ui_font(dpi, 14, 600);
        let new_small = create_ui_font(dpi, 9, 400);

        let old_fonts = [
            self.font_body,
            self.font_bold,
            self.font_section,
            self.font_title,
            self.font_small,
        ];
        self.font_body = new_body;
        self.font_bold = new_bold;
        self.font_section = new_section;
        self.font_title = new_title;
        self.font_small = new_small;

        if !self.hwnd.is_null() {
            EnumChildWindows(self.hwnd, Some(apply_font_cb), new_body as LPARAM);
            SendMessageW(self.ov_title, WM_SETFONT, new_title as WPARAM, 0);
            for h in [
                self.top_badge,
                self.btn_admin,
                self.tab_ctrl,
                self.ov_home_bk_title,
                self.ov_home_btn_backup,
                self.ov_home_rs_title,
                self.ov_home_btn_restore,
                self.ov_wz_btn_next,
                self.ov_op_btn_start,
                self.ov_pe_btn_drvload_empty,
                self.ov_pe_pair_banner,
                self.ov_pe_btn_exp_drv,
                self.drv_lbl_sel_count,
                self.drv_btn_bk_sel,
                self.app_btn_restore,
                self.ad_btn_backup,
                self.path_btn_merge,
                self.footer_badge,
                self.footer_btn_retry,
            ] {
                if !h.is_null() {
                    SendMessageW(h, WM_SETFONT, new_bold as WPARAM, 0);
                }
            }
            for h in [
                self.ov_home_pe_desc,
                self.ov_home_state_note,
                self.ov_wz_drive_help,
                self.ov_wz_content_help,
                self.ov_op_help,
                self.ov_pe_help,
                self.app_lbl_online,
                self.app_lbl_dl_dir,
                self.footer_log,
            ] {
                if !h.is_null() {
                    SendMessageW(h, WM_SETFONT, new_small as WPARAM, 0);
                }
            }
        }
        for f in old_fonts {
            if !f.is_null() {
                DeleteObject(f as _);
            }
        }
    }
}
