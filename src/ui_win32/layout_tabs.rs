use super::*;

impl AppUiState {
    pub unsafe fn layout_tab_drivers(
        &self,
        cx: i32,
        cy: i32,
        cw: i32,
        ch: i32,
        row_h: i32,
        gap: i32,
    ) {
        let mut dy = cy;
        let flt_w = self
            .combo_needed_w(
                &[
                    self.tr("Hiển thị: Theo phạm vi", "View: Active scope"),
                    self.tr(
                        "Tất cả thiết bị & Store (gồm thiếu/lỗi)",
                        "All devices & Store (incl. missing)",
                    ),
                    self.tr("Thiếu / lỗi driver", "Missing / problem drivers"),
                ],
                160,
            )
            .min((cw * 46 / 100).max(self.s(150)));
        let scan_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_DRV_BTN_SCAN)
                .map(String::as_str)
                .unwrap_or("Quét lại"),
            false,
            9,
            64,
        );
        let all_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_DRV_BTN_SEL_ALL)
                .map(String::as_str)
                .unwrap_or("Chọn tất cả đang hiển thị"),
            false,
            9,
            100,
        );
        let none_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_DRV_BTN_UNSEL)
                .map(String::as_str)
                .unwrap_or("Bỏ chọn"),
            false,
            9,
            64,
        );
        let (cnt_tw, _) =
            measure_text_px(self.hwnd, self.font_bold, &get_text(self.drv_lbl_sel_count));
        let cnt_w = (cnt_tw + self.s(12)).max(self.s(96)).min(cw);

        let vgap = self.s(4);
        let single_row_search_w = cw - flt_w - scan_w - all_w - none_w - cnt_w - gap * 5;
        if single_row_search_w >= self.s(160) {
            MoveWindow(self.drv_edit_search, cx, dy, single_row_search_w, row_h, 1);
            let mut rx = cx + single_row_search_w + gap;
            MoveWindow(self.drv_combo_filter, rx, dy, flt_w, row_h + self.s(140), 1);
            rx += flt_w + gap;
            MoveWindow(self.drv_btn_scan, rx, dy, scan_w, row_h, 1);
            rx += scan_w + gap;
            MoveWindow(self.drv_btn_sel_all, rx, dy, all_w, row_h, 1);
            rx += all_w + gap;
            MoveWindow(self.drv_btn_unsel, rx, dy, none_w, row_h, 1);
            rx += none_w + gap;
            MoveWindow(
                self.drv_lbl_sel_count,
                rx,
                dy + self.s(3),
                cnt_w,
                (row_h - self.s(6)).max(self.s(18)),
                1,
            );
            dy += row_h + vgap;
        } else {
            let row1_sw = cw - flt_w - gap;
            if row1_sw >= self.s(130) {
                MoveWindow(self.drv_edit_search, cx, dy, row1_sw, row_h, 1);
                MoveWindow(
                    self.drv_combo_filter,
                    cx + row1_sw + gap,
                    dy,
                    flt_w,
                    row_h + self.s(140),
                    1,
                );
                dy += row_h + vgap;
            } else {
                MoveWindow(self.drv_edit_search, cx, dy, cw, row_h, 1);
                dy += row_h + vgap;
                MoveWindow(
                    self.drv_combo_filter,
                    cx,
                    dy,
                    cw.min(flt_w.max(cw)),
                    row_h + self.s(140),
                    1,
                );
                dy += row_h + vgap;
            }
            dy = self.flow_widgets(
                cx,
                dy,
                cw,
                row_h,
                gap,
                vgap,
                &[
                    (self.drv_btn_scan, scan_w, row_h),
                    (self.drv_btn_sel_all, all_w, row_h),
                    (self.drv_btn_unsel, none_w, row_h),
                    (self.drv_lbl_sel_count, cnt_w, row_h - self.s(4)),
                ],
            ) + vgap;
        }

        let scope_w = self
            .combo_needed_w(
                &[
                    self.tr("Phạm vi: Chỉ driver mạng", "Scope: Network only"),
                    self.tr("Phạm vi: Ngoài mạng (bên thứ 3)", "Scope: Non-network"),
                    self.tr("Phạm vi: Tất cả bên thứ ba", "Scope: All 3rd-party"),
                    self.tr("Phạm vi: Mục đã chọn", "Scope: Selected packages"),
                ],
                165,
            )
            .min(cw);
        let bks_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_DRV_BTN_BACKUP_SEL)
                .map(String::as_str)
                .unwrap_or("Xem trước & Sao lưu..."),
            true,
            10,
            110,
        );
        let rest_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_DRV_BTN_RESTORE)
                .map(String::as_str)
                .unwrap_or("Cài driver từ thư mục"),
            false,
            9,
            90,
        );
        let rep_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_DRV_BTN_USB_REPORT)
                .map(String::as_str)
                .unwrap_or("Lưu thông tin ra USB"),
            false,
            9,
            90,
        );
        let cat_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_DRV_BTN_CATALOG)
                .map(String::as_str)
                .unwrap_or("Tìm trên Microsoft"),
            false,
            9,
            90,
        );
        let mut action_items = vec![
            (self.drv_combo_scope, scope_w, row_h + self.s(120)),
            (self.drv_btn_bk_sel, bks_w, row_h),
            (self.drv_btn_restore, rest_w, row_h),
            (self.drv_btn_usb_rep, rep_w, row_h),
            (self.drv_btn_catalog, cat_w, row_h),
        ];
        if self.is_winpe_view() {
            let dl_w = self.btn_needed_w(
                self.btn_titles
                    .get(&IDC_DRV_BTN_DRVLOAD)
                    .map(String::as_str)
                    .unwrap_or("Nạp vào phiên cứu hộ"),
                false,
                9,
                95,
            );
            action_items.push((self.drv_btn_drvload, dl_w, row_h));
        } else if self.sdio_exe_path.is_some() {
            let sdio_w = self.btn_needed_w(
                self.btn_titles
                    .get(&IDC_DRV_BTN_SDIO)
                    .map(String::as_str)
                    .unwrap_or("Mở SDIO ngoại tuyến (USB)"),
                false,
                9,
                115,
            );
            action_items.push((self.drv_btn_sdio, sdio_w, row_h));
        }
        dy = self.flow_widgets(cx, dy, cw, row_h, gap, vgap, &action_items) + vgap;

        let (d_list_h, d_det_h) =
            Self::compute_list_detail_split(dy, cy + ch, vgap, self.s(100), self.s(46));
        MoveWindow(self.drv_list, cx, dy, cw, d_list_h, 1);
        self.resize_listview_cols(
            self.drv_list,
            cw,
            &[(38, 115), (20, 80), (18, 76), (24, 90)],
        );
        if d_det_h >= self.s(24) {
            ShowWindow(self.drv_detail, SW_SHOW);
            MoveWindow(self.drv_detail, cx, dy + d_list_h + vgap, cw, d_det_h, 1);
        } else {
            ShowWindow(self.drv_detail, SW_HIDE);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub unsafe fn layout_tab_apps(
        &self,
        cx: i32,
        cy: i32,
        cw: i32,
        ch: i32,
        row_h: i32,
        gap: i32,
        sys_line_h: i32,
    ) {
        let mut ay = cy;
        let vgap = self.s(4);
        let src_w = self.combo_needed_w(
            &[
                self.tr("Mọi nguồn", "All sources"),
                "winget",
                "scoop",
                "registry",
                "msstore",
            ],
            96,
        );
        let st_w = self.combo_needed_w(
            &[
                self.tr("Mọi trạng thái", "All statuses"),
                self.tr("Đã cài", "Installed"),
                self.tr("Chưa cài", "Not installed"),
                self.tr("Khác phiên bản", "Version mismatch"),
                self.tr("Chưa xác minh", "Unverified"),
            ],
            114,
        );
        let b1_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_APP_BTN_LOAD)
                .map(String::as_str)
                .unwrap_or("Quét app trên máy"),
            false,
            9,
            88,
        );
        let b2_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_APP_BTN_OPEN_BK)
                .map(String::as_str)
                .unwrap_or("Mở danh sách backup"),
            false,
            9,
            88,
        );
        let b3_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_APP_BTN_SAVE)
                .map(String::as_str)
                .unwrap_or("Lưu danh sách"),
            false,
            9,
            80,
        );
        let a_sw = cw - src_w - st_w - b1_w - b2_w - b3_w - gap * 5;
        if a_sw >= self.s(120) {
            MoveWindow(self.app_edit_search, cx, ay, a_sw, row_h, 1);
            let mut rx = cx + a_sw + gap;
            MoveWindow(self.app_combo_src, rx, ay, src_w, row_h + self.s(120), 1);
            rx += src_w + gap;
            MoveWindow(self.app_combo_status, rx, ay, st_w, row_h + self.s(120), 1);
            rx += st_w + gap;
            MoveWindow(self.app_btn_load, rx, ay, b1_w, row_h, 1);
            rx += b1_w + gap;
            MoveWindow(self.app_btn_open_bk, rx, ay, b2_w, row_h, 1);
            rx += b2_w + gap;
            MoveWindow(self.app_btn_save, rx, ay, b3_w, row_h, 1);
            ay += row_h + vgap;
            ay = self.flow_row(
                cx,
                ay,
                cw,
                row_h,
                gap,
                vgap,
                &[
                    (self.app_btn_sel_all, IDC_APP_BTN_SEL_ALL, false),
                    (self.app_btn_unsel, IDC_APP_BTN_UNSEL, false),
                    (self.app_btn_restore, IDC_APP_BTN_RESTORE, true),
                    (self.app_btn_check_cli, IDC_APP_BTN_CHECK_CLI, false),
                    (self.app_btn_fix_cli, IDC_APP_BTN_FIX_CLI, false),
                ],
            ) + vgap;
        } else {
            let row1_sw = cw - src_w - st_w - gap * 2;
            if row1_sw >= self.s(100) {
                MoveWindow(self.app_edit_search, cx, ay, row1_sw, row_h, 1);
                MoveWindow(
                    self.app_combo_src,
                    cx + row1_sw + gap,
                    ay,
                    src_w,
                    row_h + self.s(120),
                    1,
                );
                MoveWindow(
                    self.app_combo_status,
                    cx + row1_sw + src_w + gap * 2,
                    ay,
                    st_w,
                    row_h + self.s(120),
                    1,
                );
                ay += row_h + vgap;
            } else {
                MoveWindow(self.app_edit_search, cx, ay, cw, row_h, 1);
                ay += row_h + vgap;
                ay = self.flow_widgets(
                    cx,
                    ay,
                    cw,
                    row_h,
                    gap,
                    vgap,
                    &[
                        (self.app_combo_src, src_w, row_h + self.s(120)),
                        (self.app_combo_status, st_w, row_h + self.s(120)),
                    ],
                ) + vgap;
            }
            ay = self.flow_row(
                cx,
                ay,
                cw,
                row_h,
                gap,
                vgap,
                &[
                    (self.app_btn_load, IDC_APP_BTN_LOAD, false),
                    (self.app_btn_open_bk, IDC_APP_BTN_OPEN_BK, false),
                    (self.app_btn_save, IDC_APP_BTN_SAVE, false),
                    (self.app_btn_sel_all, IDC_APP_BTN_SEL_ALL, false),
                    (self.app_btn_unsel, IDC_APP_BTN_UNSEL, false),
                    (self.app_btn_restore, IDC_APP_BTN_RESTORE, true),
                    (self.app_btn_check_cli, IDC_APP_BTN_CHECK_CLI, false),
                    (self.app_btn_fix_cli, IDC_APP_BTN_FIX_CLI, false),
                ],
            ) + vgap;
        }

        let ol_h = measure_wrapped_h(
            self.hwnd,
            self.font_small,
            &get_text(self.app_lbl_online),
            cw,
        );
        if ay + ol_h + vgap + row_h * 2 + self.s(80) <= cy + ch {
            ShowWindow(self.app_lbl_online, SW_SHOW);
            MoveWindow(self.app_lbl_online, cx, ay, cw, ol_h, 1);
            ay += ol_h + vgap;
        } else {
            ShowWindow(self.app_lbl_online, SW_HIDE);
        }

        let sc_s_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_APP_BTN_SCOOP_SEARCH)
                .map(String::as_str)
                .unwrap_or("Tìm kho gói"),
            false,
            9,
            80,
        );
        let sc_d_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_APP_BTN_SCOOP_DL)
                .map(String::as_str)
                .unwrap_or("Tải bộ cài về USB"),
            false,
            9,
            100,
        );
        let pick_w = self.s(160).min((cw * 28 / 100).max(self.s(110)));
        let sq_w = cw - sc_s_w - pick_w - sc_d_w - gap * 3;
        if sq_w < self.s(90) {
            let q1 = (cw - sc_s_w - gap).max(self.s(90));
            MoveWindow(self.app_edit_scoop_q, cx, ay, q1, row_h, 1);
            MoveWindow(
                self.app_btn_scoop_search,
                cx + q1 + gap,
                ay,
                sc_s_w,
                row_h,
                1,
            );
            ay += row_h + vgap;
            MoveWindow(
                self.app_combo_scoop_pick,
                cx,
                ay,
                (cw - sc_d_w - gap).max(self.s(120)),
                row_h + self.s(150),
                1,
            );
            MoveWindow(
                self.app_btn_scoop_dl,
                cx + cw - sc_d_w,
                ay,
                sc_d_w,
                row_h,
                1,
            );
        } else {
            MoveWindow(self.app_edit_scoop_q, cx, ay, sq_w, row_h, 1);
            MoveWindow(
                self.app_btn_scoop_search,
                cx + sq_w + gap,
                ay,
                sc_s_w,
                row_h,
                1,
            );
            MoveWindow(
                self.app_combo_scoop_pick,
                cx + sq_w + gap * 2 + sc_s_w,
                ay,
                pick_w,
                row_h + self.s(150),
                1,
            );
            MoveWindow(
                self.app_btn_scoop_dl,
                cx + cw - sc_d_w,
                ay,
                sc_d_w,
                row_h,
                1,
            );
        }
        ay += row_h + vgap;

        let pi_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_APP_BTN_PICK_INST_DIR)
                .map(String::as_str)
                .unwrap_or("Nơi cài đặt..."),
            false,
            9,
            84,
        );
        let stack_inst = cw < self.s(440);
        let dl_lbl_h = sys_line_h.max(self.s(18));
        if stack_inst {
            MoveWindow(self.app_lbl_dl_dir, cx, ay, cw, dl_lbl_h, 1);
            ay += dl_lbl_h + vgap;
            MoveWindow(
                self.app_edit_inst_dir,
                cx,
                ay,
                (cw - pi_w - gap).max(self.s(110)),
                row_h,
                1,
            );
            MoveWindow(self.app_btn_pick_inst, cx + cw - pi_w, ay, pi_w, row_h, 1);
        } else {
            let dl_lbl_w = (cw * 40 / 100).max(self.s(130));
            let dl_y_off = ((row_h - dl_lbl_h) / 2).max(0);
            MoveWindow(
                self.app_lbl_dl_dir,
                cx,
                ay + dl_y_off,
                dl_lbl_w,
                dl_lbl_h,
                1,
            );
            let ix = cx + dl_lbl_w + gap;
            let irem = cw - dl_lbl_w - gap;
            MoveWindow(
                self.app_edit_inst_dir,
                ix,
                ay,
                (irem - pi_w - gap).max(self.s(90)),
                row_h,
                1,
            );
            MoveWindow(self.app_btn_pick_inst, cx + cw - pi_w, ay, pi_w, row_h, 1);
        }
        ay += row_h + vgap;

        let (a_list_h, a_det_h) =
            Self::compute_list_detail_split(ay, cy + ch, vgap, self.s(84), self.s(48));
        MoveWindow(self.app_list, cx, ay, cw, a_list_h, 1);
        self.resize_listview_cols(
            self.app_list,
            cw,
            &[(23, 85), (21, 80), (13, 62), (9, 50), (14, 66), (20, 82)],
        );
        if a_det_h >= self.s(24) {
            ShowWindow(self.app_detail, SW_SHOW);
            MoveWindow(self.app_detail, cx, ay + a_list_h + vgap, cw, a_det_h, 1);
        } else {
            ShowWindow(self.app_detail, SW_HIDE);
        }
    }

    pub unsafe fn layout_tab_appdata(
        &self,
        cx: i32,
        cy: i32,
        cw: i32,
        ch: i32,
        row_h: i32,
        gap: i32,
    ) {
        let mut ady = cy;
        let vgap = self.s(4);

        ady = self.flow_row(
            cx,
            ady,
            cw,
            row_h,
            gap,
            vgap,
            &[
                (self.ad_btn_backup, IDC_AD_BTN_BACKUP, true),
                (self.ad_btn_scan_live, IDC_AD_BTN_SCAN_LIVE, false),
                (self.ad_btn_scan_winpe, IDC_AD_BTN_SCAN_WINPE, false),
                (self.ad_btn_add_file, IDC_AD_BTN_ADD_FILE, false),
                (self.ad_btn_add_folder, IDC_AD_BTN_ADD_FOLDER, false),
                (self.ad_btn_open_manifest, IDC_AD_BTN_OPEN_MANIFEST, false),
                (self.ad_btn_add_zalo, IDC_AD_BTN_ADD_ZALO, false),
                (self.ad_btn_vault, IDC_AD_BTN_VAULT, false),
                (self.ad_btn_restore, IDC_AD_BTN_RESTORE, false),
                (self.ad_btn_sel_all, IDC_AD_BTN_SEL_ALL, false),
                (self.ad_btn_unsel, IDC_AD_BTN_UNSEL, false),
            ],
        ) + vgap;

        let (ad_list_h, ad_det_h) =
            Self::compute_list_detail_split(ady, cy + ch, vgap, self.s(84), self.s(48));
        MoveWindow(self.ad_list, cx, ady, cw, ad_list_h, 1);
        self.resize_listview_cols(
            self.ad_list,
            cw,
            &[(22, 85), (13, 62), (27, 95), (24, 90), (14, 68)],
        );
        if ad_det_h >= self.s(24) {
            ShowWindow(self.ad_detail, SW_SHOW);
            MoveWindow(self.ad_detail, cx, ady + ad_list_h + vgap, cw, ad_det_h, 1);
        } else {
            ShowWindow(self.ad_detail, SW_HIDE);
        }
    }

    pub unsafe fn layout_tab_path(&self, cx: i32, cy: i32, cw: i32, ch: i32, row_h: i32, gap: i32) {
        let mut py = cy;
        let sc_w = self
            .combo_needed_w(
                &[
                    self.tr("PATH người dùng (HKCU)", "User PATH (HKCU)"),
                    self.tr("PATH hệ thống (HKLM)", "System PATH (HKLM)"),
                ],
                200,
            )
            .min(cw);
        MoveWindow(self.path_combo_scope, cx, py, sc_w, row_h + self.s(100), 1);
        if cw - sc_w - gap >= self.s(260) {
            let after_sc = self.flow_row(
                cx + sc_w + gap,
                py,
                (cw - sc_w - gap).max(160),
                row_h,
                gap,
                self.s(6),
                &[
                    (self.path_btn_load, IDC_PATH_BTN_LOAD, false),
                    (self.path_btn_backup, IDC_PATH_BTN_BACKUP, false),
                    (self.path_btn_open_bk, IDC_PATH_BTN_OPEN_BK, false),
                ],
            );
            py = after_sc + self.s(6);
        } else {
            py += row_h + self.s(6);
            py = self.flow_row(
                cx,
                py,
                cw,
                row_h,
                gap,
                self.s(6),
                &[
                    (self.path_btn_load, IDC_PATH_BTN_LOAD, false),
                    (self.path_btn_backup, IDC_PATH_BTN_BACKUP, false),
                    (self.path_btn_open_bk, IDC_PATH_BTN_OPEN_BK, false),
                ],
            ) + self.s(6);
        }

        let ap_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_PATH_BTN_APPLY_EDIT)
                .map(String::as_str)
                .unwrap_or("Cập nhật mục chọn"),
            false,
            12,
            100,
        );
        let sg_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_PATH_BTN_SUGGEST)
                .map(String::as_str)
                .unwrap_or("Dùng gợi ý"),
            false,
            12,
            90,
        );
        let ed_w = (cw - ap_w - sg_w - gap * 2).max(140);
        if cw - ap_w - sg_w - gap * 2 < self.s(140) {
            MoveWindow(self.path_edit_sel, cx, py, cw, row_h, 1);
            py += row_h + self.s(6);
            py = self.flow_row(
                cx,
                py,
                cw,
                row_h,
                gap,
                self.s(6),
                &[
                    (self.path_btn_apply_edit, IDC_PATH_BTN_APPLY_EDIT, false),
                    (self.path_btn_suggest, IDC_PATH_BTN_SUGGEST, false),
                ],
            ) + self.s(6);
        } else {
            MoveWindow(self.path_edit_sel, cx, py, ed_w, row_h, 1);
            MoveWindow(
                self.path_btn_apply_edit,
                cx + ed_w + gap,
                py,
                ap_w,
                row_h,
                1,
            );
            MoveWindow(
                self.path_btn_suggest,
                cx + ed_w + gap * 2 + ap_w,
                py,
                sg_w,
                row_h,
                1,
            );
            py += row_h + self.s(6);
        }

        let merge_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_PATH_BTN_MERGE)
                .map(String::as_str)
                .unwrap_or("Thêm vào PATH"),
            true,
            12,
            140,
        );
        let undo_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_PATH_BTN_UNDO)
                .map(String::as_str)
                .unwrap_or("Hoàn tác User PATH"),
            false,
            12,
            130,
        );
        if self.path_scope == PathScope::System {
            let chk_txt = get_text(self.path_chk_sys);
            let (cw_chk, _) = measure_text_px(self.hwnd, self.font_body, &chk_txt);
            let need_chk = cw_chk + self.s(26);
            if need_chk + merge_w + undo_w + gap * 2 > cw {
                MoveWindow(self.path_chk_sys, cx, py, cw, self.s(22), 1);
                py += self.s(26);
                py = self.flow_row(
                    cx,
                    py,
                    cw,
                    row_h,
                    gap,
                    self.s(6),
                    &[
                        (self.path_btn_merge, IDC_PATH_BTN_MERGE, true),
                        (self.path_btn_undo, IDC_PATH_BTN_UNDO, false),
                    ],
                ) + self.s(6);
            } else {
                MoveWindow(
                    self.path_chk_sys,
                    cx,
                    py + self.s(2),
                    need_chk,
                    self.s(22),
                    1,
                );
                MoveWindow(self.path_btn_undo, cx + cw - undo_w, py, undo_w, row_h, 1);
                MoveWindow(
                    self.path_btn_merge,
                    cx + cw - undo_w - gap - merge_w,
                    py,
                    merge_w,
                    row_h,
                    1,
                );
                py += row_h + self.s(6);
            }
        } else {
            ShowWindow(self.path_chk_sys, SW_HIDE);
            py = self.flow_row(
                cx,
                py,
                cw,
                row_h,
                gap,
                self.s(6),
                &[
                    (self.path_btn_merge, IDC_PATH_BTN_MERGE, true),
                    (self.path_btn_undo, IDC_PATH_BTN_UNDO, false),
                ],
            ) + self.s(6);
        }

        let vgap = self.s(4);

        let (p_list_h, p_det_h) =
            Self::compute_list_detail_split(py, cy + ch, vgap, self.s(84), self.s(48));
        MoveWindow(self.path_list, cx, py, cw, p_list_h, 1);
        self.resize_listview_cols(
            self.path_list,
            cw,
            &[(5, 28), (31, 95), (28, 90), (14, 65), (22, 85)],
        );
        if p_det_h >= self.s(24) {
            ShowWindow(self.path_detail, SW_SHOW);
            MoveWindow(self.path_detail, cx, py + p_list_h + vgap, cw, p_det_h, 1);
        } else {
            ShowWindow(self.path_detail, SW_HIDE);
        }
    }
}
