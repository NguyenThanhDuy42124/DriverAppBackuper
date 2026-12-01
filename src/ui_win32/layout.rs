use super::*;

impl AppUiState {
    pub unsafe fn show_active_tab(&self) {
        let t0 = self.active_tab == 0;
        let t1 = self.active_tab == 1;
        let t2 = self.active_tab == 2;
        let t3 = self.active_tab == 3;
        let t4 = self.active_tab == 4;

        let winpe = self.is_winpe_view();
        let home_v = t0 && !winpe && self.ov_view == OverviewView::Home;
        let step_any = t0
            && !winpe
            && matches!(
                self.ov_view,
                OverviewView::BackupStep1 | OverviewView::BackupStep2 | OverviewView::BackupStep3
            );
        let step1_v = t0 && !winpe && self.ov_view == OverviewView::BackupStep1;
        let step2_v = t0 && !winpe && self.ov_view == OverviewView::BackupStep2;
        let step3_v = t0 && !winpe && self.ov_view == OverviewView::BackupStep3;
        let opened_v = t0 && !winpe && self.ov_view == OverviewView::OpenedBackup;
        let pe_v = t0 && winpe;
        let pe_empty = pe_v && self.partitions.is_empty();
        let pe_ready = pe_v && !self.partitions.is_empty();

        let set_vis = |list: &[HWND], show: bool| {
            let cmd = if show { SW_SHOW } else { SW_HIDE };
            for &h in list {
                ShowWindow(h, cmd);
            }
        };

        set_vis(
            &[
                self.ov_title,
                self.ov_subtitle,
                self.ov_home_bk_title,
                self.ov_home_bk_desc,
                self.ov_home_btn_backup,
                self.ov_home_rs_title,
                self.ov_home_rs_desc,
                self.ov_home_btn_restore,
                self.ov_home_pe_desc,
                self.ov_home_btn_winpe,
                self.ov_home_state_note,
            ],
            home_v,
        );
        set_vis(
            &[
                self.ov_step_bar,
                self.ov_wz_btn_back,
                self.ov_wz_btn_next,
                self.ov_wz_btn_home,
            ],
            step_any,
        );
        set_vis(
            &[
                self.ov_wz_step1_lbl,
                self.ov_wz_combo_drive,
                self.ov_wz_edit_dest,
                self.ov_wz_btn_pick_dest,
                self.ov_wz_drive_help,
            ],
            step1_v,
        );
        set_vis(
            &[
                self.ov_chk_drv,
                self.ov_chk_net,
                self.ov_chk_apps,
                self.ov_chk_appdata,
                self.ov_chk_path,
                self.ov_chk_vault,
                self.ov_btn_cfg_vault,
                self.ov_wz_content_help,
            ],
            step2_v,
        );
        set_vis(&[self.ov_wz_review_edit], step3_v);

        set_vis(
            &[
                self.ov_op_path_lbl,
                self.ov_op_btn_change,
                self.ov_op_btn_home,
                self.ov_op_list,
                self.ov_op_help,
                self.ov_op_btn_start,
                self.ov_op_btn_go_drv,
                self.ov_op_btn_go_app,
                self.ov_op_btn_go_appdata,
                self.ov_op_btn_go_path,
                self.ov_op_btn_open_vault,
            ],
            opened_v,
        );

        set_vis(&[self.ov_pe_btn_back_win], pe_v);
        set_vis(
            &[
                self.ov_pe_alert,
                self.ov_pe_btn_rescan_empty,
                self.ov_pe_btn_drvload_empty,
            ],
            pe_empty,
        );
        set_vis(
            &[
                self.ov_pe_lbl_part,
                self.ov_pe_combo_part,
                self.ov_pe_btn_rescan,
                self.ov_pe_lbl_profile,
                self.ov_pe_combo_profile,
                self.ov_pe_lbl_usb,
                self.ov_pe_combo_usb,
                self.ov_pe_btn_pick_usb,
                self.ov_pe_pair_banner,
                self.ov_pe_btn_exp_drv,
                self.ov_pe_btn_add_drv,
                self.ov_pe_btn_exp_cfg,
                self.ov_pe_btn_drvload,
                self.ov_pe_help,
            ],
            pe_ready,
        );

        set_vis(
            &[
                self.drv_edit_search,
                self.drv_combo_filter,
                self.drv_combo_scope,
                self.drv_btn_scan,
                self.drv_btn_sel_all,
                self.drv_btn_unsel,
                self.drv_lbl_sel_count,
                self.drv_btn_restore,
                self.drv_btn_bk_sel,
                self.drv_btn_usb_rep,
                self.drv_btn_catalog,
                self.drv_list,
                self.drv_detail,
            ],
            t1,
        );
        ShowWindow(
            self.drv_btn_drvload,
            if t1 && winpe { SW_SHOW } else { SW_HIDE },
        );
        ShowWindow(
            self.drv_btn_sdio,
            if t1 && !winpe && self.sdio_exe_path.is_some() {
                SW_SHOW
            } else {
                SW_HIDE
            },
        );
        set_vis(
            &[
                self.app_edit_search,
                self.app_combo_src,
                self.app_combo_status,
                self.app_btn_load,
                self.app_btn_open_bk,
                self.app_btn_save,
                self.app_btn_sel_all,
                self.app_btn_unsel,
                self.app_lbl_online,
                self.app_edit_scoop_q,
                self.app_btn_scoop_search,
                self.app_combo_scoop_pick,
                self.app_btn_scoop_dl,
                self.app_lbl_dl_dir,
                self.app_edit_inst_dir,
                self.app_btn_pick_inst,
                self.app_btn_restore,
                self.app_btn_check_cli,
                self.app_btn_fix_cli,
                self.app_list,
                self.app_detail,
            ],
            t2,
        );
        set_vis(
            &[
                self.ad_btn_scan_live,
                self.ad_btn_scan_winpe,
                self.ad_btn_add_file,
                self.ad_btn_add_folder,
                self.ad_btn_open_manifest,
                self.ad_btn_sel_all,
                self.ad_btn_unsel,
                self.ad_btn_backup,
                self.ad_btn_restore,
                self.ad_btn_add_zalo,
                self.ad_btn_vault,
                self.ad_list,
                self.ad_detail,
            ],
            t3,
        );
        set_vis(
            &[
                self.path_combo_scope,
                self.path_btn_load,
                self.path_btn_backup,
                self.path_btn_open_bk,
                self.path_edit_sel,
                self.path_btn_apply_edit,
                self.path_btn_suggest,
                self.path_btn_merge,
                self.path_btn_undo,
                self.path_list,
                self.path_detail,
            ],
            t4,
        );
        ShowWindow(
            self.path_chk_sys,
            if t4 && self.path_scope == PathScope::System {
                SW_SHOW
            } else {
                SW_HIDE
            },
        );
    }

    pub unsafe fn layout(&mut self) {
        self.cards.clear();
        let mut rc: RECT = std::mem::zeroed();
        GetClientRect(self.hwnd, &mut rc);
        let w = (rc.right - rc.left).max(400);
        let h = (rc.bottom - rc.top).max(320);

        let (_, sys_line_h) = measure_text_px(self.hwnd, self.font_body, "Xg");
        let compact_v = h < self.s(500);
        let pad = if compact_v { self.s(9) } else { self.s(12) };
        let gap = if compact_v { self.s(6) } else { self.s(8) };
        let row_h = (sys_line_h + if compact_v { self.s(7) } else { self.s(10) })
            .max(self.s(if compact_v { 23 } else { 26 }));
        let avail_inner = (w - pad * 2).max(240);
        let narrow = avail_inner < self.s(860);

        // Top header bar (single row or responsive wrapped rows if narrow)
        let badge_w = self.btn_needed_w(&self.top_badge_text, true, 10, 84);
        let lang_w = self.combo_needed_w(&["Tiếng Việt", "English"], 100);
        let mode_w = self.combo_needed_w(
            &[
                self.tr("Chế độ: Windows", "Mode: Windows"),
                self.tr("Chế độ: WinPE", "Mode: WinPE"),
            ],
            140,
        );
        let open_w = self.btn_needed_w(
            self.btn_titles
                .get(&IDC_BTN_OPEN_OUTPUT)
                .map(String::as_str)
                .unwrap_or("Mở thư mục"),
            false,
            12,
            96,
        );
        let show_adm = self
            .system_info
            .as_ref()
            .map(|s| !s.is_admin)
            .unwrap_or(true);
        let adm_w = if show_adm {
            self.btn_needed_w(
                self.btn_titles
                    .get(&IDC_BTN_ADMIN)
                    .map(String::as_str)
                    .unwrap_or("Chạy quyền quản trị"),
                false,
                12,
                110,
            )
        } else {
            0
        };

        let right_controls_w =
            lang_w + gap + mode_w + gap + open_w + if show_adm { gap + adm_w } else { 0 };
        let header_wraps = (w - pad * 2 - badge_w - gap - right_controls_w) < self.s(200);

        MoveWindow(
            self.top_badge,
            pad,
            pad + self.s(2),
            badge_w,
            row_h - self.s(4),
            1,
        );
        let sys_h = sys_line_h.max(self.s(18));
        let sys_y_off = ((row_h - sys_h) / 2).max(self.s(2));
        let top_bar_h = if header_wraps {
            MoveWindow(
                self.lbl_sys,
                pad + badge_w + gap,
                pad + sys_y_off,
                (w - pad * 2 - badge_w - gap).max(120),
                sys_h,
                1,
            );
            let y2 = pad + row_h + self.s(6);
            let mut hdr_items = vec![
                (self.combo_lang, lang_w, row_h + self.s(120)),
                (self.combo_mode, mode_w, row_h + self.s(120)),
            ];
            if show_adm {
                hdr_items.push((self.btn_admin, adm_w, row_h));
            }
            hdr_items.push((self.btn_open_output, open_w, row_h));
            let hdr_end =
                self.flow_widgets(pad, y2, avail_inner, row_h, gap, self.s(6), &hdr_items);
            (hdr_end - pad + self.s(6)).max(row_h * 2 + self.s(10))
        } else {
            let mut rx = w - pad - open_w;
            MoveWindow(self.btn_open_output, rx, pad, open_w, row_h, 1);
            if show_adm {
                rx -= gap + adm_w;
                MoveWindow(self.btn_admin, rx, pad, adm_w, row_h, 1);
            }
            rx -= gap + mode_w;
            MoveWindow(self.combo_mode, rx, pad, mode_w, row_h + self.s(120), 1);
            rx -= gap + lang_w;
            MoveWindow(self.combo_lang, rx, pad, lang_w, row_h + self.s(120), 1);
            let sys_w = (rx - (pad + badge_w + gap * 2)).max(120);
            MoveWindow(
                self.lbl_sys,
                pad + badge_w + gap,
                pad + sys_y_off,
                sys_w,
                sys_h,
                1,
            );
            row_h + self.s(8)
        };

        // Footer height depends on wrapped status text + optional detailed log
        let f_retry_txt = self
            .btn_titles
            .get(&IDC_FOOTER_BTN_RETRY)
            .map(String::as_str)
            .unwrap_or("Thử lại");
        let f_tog_txt = self
            .btn_titles
            .get(&IDC_FOOTER_BTN_TOGGLE)
            .map(String::as_str)
            .unwrap_or("Xem chi tiết (+)");
        let f_badge_w = self.btn_needed_w(&self.footer_badge_text, true, 10, 76);
        let f_tog_w = self.btn_needed_w(f_tog_txt, false, 10, 110);
        let f_retry_w = if self.last_retry.is_some() {
            self.btn_needed_w(f_retry_txt, true, 10, 72)
        } else {
            0
        };
        let f_prog_w = if avail_inner < self.s(620) {
            self.s(76)
        } else {
            self.s(118)
        };
        let mut fx_r_calc = w - pad - f_tog_w;
        if self.last_retry.is_some() {
            fx_r_calc -= gap + f_retry_w;
        }
        fx_r_calc -= gap + f_prog_w;
        let st_x = pad + f_badge_w + gap;
        let st_w = (fx_r_calc - st_x - gap).max(120);
        let st_txt = get_text(self.footer_status);
        let st_h = measure_wrapped_h(self.hwnd, self.font_body, &st_txt, st_w)
            .clamp(self.s(20), self.s(54));
        let footer_top_h = row_h.max(st_h);
        let log_h = if self.log_expanded { self.s(92) } else { 0 };
        let footer_h = footer_top_h
            + self.s(10)
            + if self.log_expanded {
                log_h + self.s(8)
            } else {
                0
            };

        let fy = h - footer_h - pad / 2;
        let mut fx_r = w - pad - f_tog_w;
        MoveWindow(self.footer_btn_toggle, fx_r, fy, f_tog_w, row_h, 1);
        if self.last_retry.is_some() {
            fx_r -= gap + f_retry_w;
            MoveWindow(self.footer_btn_retry, fx_r, fy, f_retry_w, row_h, 1);
        }
        fx_r -= gap + f_prog_w;
        MoveWindow(
            self.footer_progress,
            fx_r,
            fy + self.s(6),
            f_prog_w,
            self.s(16),
            1,
        );
        MoveWindow(
            self.footer_badge,
            pad,
            fy + self.s(2),
            f_badge_w,
            row_h - self.s(4),
            1,
        );
        let st_y_off = if st_h <= row_h {
            ((row_h - st_h) / 2).max(0)
        } else {
            0
        };
        MoveWindow(self.footer_status, st_x, fy + st_y_off, st_w, st_h, 1);
        if self.log_expanded {
            MoveWindow(
                self.footer_log,
                pad,
                fy + footer_top_h + self.s(6),
                avail_inner,
                log_h,
                1,
            );
            ShowWindow(self.footer_log, SW_SHOW);
        } else {
            ShowWindow(self.footer_log, SW_HIDE);
        }

        // Tab strip at top, custom framed body container underneath so cards render cleanly
        let tab_y = pad + top_bar_h;
        let tab_strip_h = self.s(26);
        MoveWindow(self.tab_ctrl, pad, tab_y, avail_inner, tab_strip_h, 1);
        let body_y = tab_y + tab_strip_h - 1;
        let body_h = (fy - self.s(6) - body_y).max(120);
        self.cards.push(CardBox {
            rect: RECT {
                left: pad,
                top: body_y,
                right: w - pad,
                bottom: body_y + body_h,
            },
            bg: COL_BG_WINDOW,
            border: COL_BORDER,
        });

        let cx = pad + self.s(12);
        let cw = (avail_inner - self.s(24)).max(240);
        let cy = body_y + self.s(12);
        let ch = (body_y + body_h - self.s(10) - cy).max(100);

        let winpe = self.is_winpe_view();

        if self.active_tab == 0 {
            self.layout_tab_overview(cx, cy, cw, ch, body_y, body_h, row_h, gap, narrow, winpe);
        } else if self.active_tab == 1 {
            self.layout_tab_drivers(cx, cy, cw, ch, row_h, gap);
        } else if self.active_tab == 2 {
            self.layout_tab_apps(cx, cy, cw, ch, row_h, gap, sys_line_h);
        } else if self.active_tab == 3 {
            self.layout_tab_appdata(cx, cy, cw, ch, row_h, gap);
        } else if self.active_tab == 4 {
            self.layout_tab_path(cx, cy, cw, ch, row_h, gap);
        }

        RedrawWindow(
            self.hwnd,
            std::ptr::null(),
            std::ptr::null_mut(),
            RDW_INVALIDATE | RDW_ALLCHILDREN,
        );
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn layout_tab_overview(
        &mut self,
        cx: i32,
        cy: i32,
        cw: i32,
        ch: i32,
        body_y: i32,
        body_h: i32,
        row_h: i32,
        gap: i32,
        narrow: bool,
        winpe: bool,
    ) {
        if !winpe {
            match self.ov_view {
                OverviewView::Home => {
                    let compact_h = ch < self.s(300);
                    let mut y = cy;
                    let title_txt = get_text(self.ov_title);
                    let title_h = measure_wrapped_h(self.hwnd, self.font_title, &title_txt, cw)
                        .max(if compact_h { self.s(20) } else { self.s(24) });
                    MoveWindow(self.ov_title, cx, y, cw, title_h, 1);
                    y += title_h + if compact_h { 0 } else { self.s(2) };
                    let sub_txt = get_text(self.ov_subtitle);
                    let sub_h = measure_wrapped_h(self.hwnd, self.font_body, &sub_txt, cw);
                    MoveWindow(self.ov_subtitle, cx, y, cw, sub_h, 1);
                    y += sub_h + if compact_h { self.s(4) } else { self.s(12) };

                    let cp = if compact_h { self.s(7) } else { self.s(14) };
                    let cta_h = if compact_h {
                        row_h.min(self.s(25))
                    } else {
                        self.s(34)
                    };
                    let card_title_h = if compact_h { self.s(17) } else { self.s(20) };
                    let card_title_step = if compact_h { self.s(17) } else { self.s(22) };
                    let card_cta_gap = if compact_h { self.s(5) } else { self.s(10) };
                    let card_bottom_gap = if compact_h { self.s(5) } else { self.s(10) };
                    let bk_btn_w = self.btn_needed_w(
                        self.btn_titles
                            .get(&IDC_OV_HOME_BTN_BACKUP)
                            .map(String::as_str)
                            .unwrap_or("Tạo bản sao lưu"),
                        true,
                        16,
                        160,
                    );
                    let rs_btn_w = self.btn_needed_w(
                        self.btn_titles
                            .get(&IDC_OV_HOME_BTN_RESTORE)
                            .map(String::as_str)
                            .unwrap_or("Mở bản sao lưu"),
                        false,
                        16,
                        160,
                    );
                    let min_half_w = bk_btn_w.max(rs_btn_w) + cp * 2 + self.s(12);
                    let home_stacked = cw < (min_half_w * 2 + self.s(12)).max(self.s(380));
                    if home_stacked {
                        let bk_desc = get_text(self.ov_home_bk_desc);
                        let bh1 =
                            measure_wrapped_h(self.hwnd, self.font_body, &bk_desc, cw - cp * 2);
                        let card1_h = cp + self.s(24) + bh1 + self.s(10) + cta_h + cp;
                        self.cards.push(CardBox {
                            rect: RECT {
                                left: cx,
                                top: y,
                                right: cx + cw,
                                bottom: y + card1_h,
                            },
                            bg: COL_BG_SURFACE,
                            border: COL_BORDER,
                        });
                        MoveWindow(
                            self.ov_home_bk_title,
                            cx + cp,
                            y + cp,
                            cw - cp * 2,
                            self.s(22),
                            1,
                        );
                        MoveWindow(
                            self.ov_home_bk_desc,
                            cx + cp,
                            y + cp + self.s(24),
                            cw - cp * 2,
                            bh1,
                            1,
                        );
                        MoveWindow(
                            self.ov_home_btn_backup,
                            cx + cp,
                            y + cp + self.s(24) + bh1 + self.s(10),
                            bk_btn_w,
                            cta_h,
                            1,
                        );
                        y += card1_h + self.s(10);

                        let rs_desc = get_text(self.ov_home_rs_desc);
                        let bh2 =
                            measure_wrapped_h(self.hwnd, self.font_body, &rs_desc, cw - cp * 2);
                        let card2_h = cp + self.s(24) + bh2 + self.s(10) + cta_h + cp;
                        self.cards.push(CardBox {
                            rect: RECT {
                                left: cx,
                                top: y,
                                right: cx + cw,
                                bottom: y + card2_h,
                            },
                            bg: COL_BG_SURFACE,
                            border: COL_BORDER,
                        });
                        MoveWindow(
                            self.ov_home_rs_title,
                            cx + cp,
                            y + cp,
                            cw - cp * 2,
                            self.s(22),
                            1,
                        );
                        MoveWindow(
                            self.ov_home_rs_desc,
                            cx + cp,
                            y + cp + self.s(24),
                            cw - cp * 2,
                            bh2,
                            1,
                        );
                        MoveWindow(
                            self.ov_home_btn_restore,
                            cx + cp,
                            y + cp + self.s(24) + bh2 + self.s(10),
                            rs_btn_w,
                            cta_h,
                            1,
                        );
                        y += card2_h + self.s(10);
                    } else {
                        let card_w = (cw - self.s(12)) / 2;
                        let bk_desc = get_text(self.ov_home_bk_desc);
                        let rs_desc = get_text(self.ov_home_rs_desc);
                        let bh1 =
                            measure_wrapped_h(self.hwnd, self.font_body, &bk_desc, card_w - cp * 2);
                        let bh2 =
                            measure_wrapped_h(self.hwnd, self.font_body, &rs_desc, card_w - cp * 2);
                        let desc_h = bh1.max(bh2);
                        let card_h = cp + card_title_step + desc_h + card_cta_gap + cta_h + cp;
                        self.cards.push(CardBox {
                            rect: RECT {
                                left: cx,
                                top: y,
                                right: cx + card_w,
                                bottom: y + card_h,
                            },
                            bg: COL_BG_SURFACE,
                            border: COL_BORDER,
                        });
                        let cx2 = cx + card_w + self.s(12);
                        self.cards.push(CardBox {
                            rect: RECT {
                                left: cx2,
                                top: y,
                                right: cx2 + card_w,
                                bottom: y + card_h,
                            },
                            bg: COL_BG_SURFACE,
                            border: COL_BORDER,
                        });
                        MoveWindow(
                            self.ov_home_bk_title,
                            cx + cp,
                            y + cp,
                            card_w - cp * 2,
                            card_title_h,
                            1,
                        );
                        MoveWindow(
                            self.ov_home_bk_desc,
                            cx + cp,
                            y + cp + card_title_step,
                            card_w - cp * 2,
                            desc_h,
                            1,
                        );
                        MoveWindow(
                            self.ov_home_btn_backup,
                            cx + cp,
                            y + cp + card_title_step + desc_h + card_cta_gap,
                            bk_btn_w.min(card_w - cp * 2),
                            cta_h,
                            1,
                        );

                        MoveWindow(
                            self.ov_home_rs_title,
                            cx2 + cp,
                            y + cp,
                            card_w - cp * 2,
                            card_title_h,
                            1,
                        );
                        MoveWindow(
                            self.ov_home_rs_desc,
                            cx2 + cp,
                            y + cp + card_title_step,
                            card_w - cp * 2,
                            desc_h,
                            1,
                        );
                        MoveWindow(
                            self.ov_home_btn_restore,
                            cx2 + cp,
                            y + cp + card_title_step + desc_h + card_cta_gap,
                            rs_btn_w.min(card_w - cp * 2),
                            cta_h,
                            1,
                        );
                        y += card_h + card_bottom_gap;
                    }

                    // Offline/WinPE secondary card at bottom
                    let pe_txt = get_text(self.ov_home_pe_desc);
                    let pe_btn_txt = self
                        .btn_titles
                        .get(&IDC_OV_HOME_BTN_WINPE)
                        .map(String::as_str)
                        .unwrap_or("Mở khu vực WinPE");
                    let pe_bw = self
                        .btn_needed_w(pe_btn_txt, false, 12, 180)
                        .min((cw - cp * 2).max(160));
                    if cw - cp * 3 - pe_bw < self.s(140) {
                        let dh =
                            measure_wrapped_h(self.hwnd, self.font_small, &pe_txt, cw - cp * 2);
                        let ch_pe = self.s(8) + dh + self.s(6) + row_h + self.s(8);
                        self.cards.push(CardBox {
                            rect: RECT {
                                left: cx,
                                top: y,
                                right: cx + cw,
                                bottom: y + ch_pe,
                            },
                            bg: COL_BG_SUBTLE,
                            border: COL_BORDER,
                        });
                        MoveWindow(
                            self.ov_home_pe_desc,
                            cx + cp,
                            y + self.s(8),
                            cw - cp * 2,
                            dh,
                            1,
                        );
                        MoveWindow(
                            self.ov_home_btn_winpe,
                            cx + cp,
                            y + self.s(8) + dh + self.s(6),
                            pe_bw,
                            row_h,
                            1,
                        );
                        y += ch_pe + self.s(6);
                    } else {
                        let desc_w = cw - cp * 3 - pe_bw;
                        let dh = measure_wrapped_h(self.hwnd, self.font_small, &pe_txt, desc_w);
                        let pe_pad = if compact_h { self.s(6) } else { self.s(10) };
                        let row_pe_h = row_h.max(dh) + pe_pad;
                        self.cards.push(CardBox {
                            rect: RECT {
                                left: cx,
                                top: y,
                                right: cx + cw,
                                bottom: y + row_pe_h,
                            },
                            bg: COL_BG_SUBTLE,
                            border: COL_BORDER,
                        });
                        MoveWindow(
                            self.ov_home_pe_desc,
                            cx + cp,
                            y + ((row_pe_h - dh) / 2).max(self.s(3)),
                            desc_w,
                            dh,
                            1,
                        );
                        MoveWindow(
                            self.ov_home_btn_winpe,
                            cx + cw - cp - pe_bw,
                            y + ((row_pe_h - row_h) / 2).max(self.s(3)),
                            pe_bw,
                            row_h,
                            1,
                        );
                        y += row_pe_h + self.s(6);
                    }

                    let note_txt = get_text(self.ov_home_state_note);
                    let nh = measure_wrapped_h(self.hwnd, self.font_small, &note_txt, cw);
                    let avail_note = body_y + body_h - self.s(6) - y;
                    if avail_note >= self.s(16) {
                        ShowWindow(self.ov_home_state_note, SW_SHOW);
                        MoveWindow(self.ov_home_state_note, cx, y, cw, nh.min(avail_note), 1);
                    } else {
                        ShowWindow(self.ov_home_state_note, SW_HIDE);
                    }
                }
                OverviewView::BackupStep1
                | OverviewView::BackupStep2
                | OverviewView::BackupStep3 => {
                    let mut y = cy;
                    MoveWindow(self.ov_step_bar, cx, y, cw, self.s(20), 1);
                    y += self.s(24);
                    let nav_gap = self.s(8);
                    let box_h = (ch - self.s(24) - row_h - nav_gap).max(self.s(100));
                    let cp = if box_h < self.s(240) {
                        self.s(8)
                    } else {
                        self.s(14)
                    };
                    self.cards.push(CardBox {
                        rect: RECT {
                            left: cx,
                            top: y,
                            right: cx + cw,
                            bottom: y + box_h,
                        },
                        bg: COL_BG_SURFACE,
                        border: COL_BORDER,
                    });

                    let mut iy = y + cp;
                    match self.ov_view {
                        OverviewView::BackupStep1 => {
                            MoveWindow(
                                self.ov_wz_step1_lbl,
                                cx + cp,
                                iy,
                                cw - cp * 2,
                                self.s(20),
                                1,
                            );
                            iy += self.s(24);
                            MoveWindow(
                                self.ov_wz_combo_drive,
                                cx + cp,
                                iy,
                                cw - cp * 2,
                                row_h + self.s(160),
                                1,
                            );
                            iy += row_h + self.s(10);
                            let p_w = self.btn_needed_w(
                                self.btn_titles
                                    .get(&IDC_OV_WZ_BTN_PICK_DEST)
                                    .map(String::as_str)
                                    .unwrap_or("Chọn thư mục USB..."),
                                false,
                                12,
                                130,
                            );
                            MoveWindow(
                                self.ov_wz_edit_dest,
                                cx + cp,
                                iy,
                                (cw - cp * 2 - p_w - gap).max(self.s(160)),
                                row_h,
                                1,
                            );
                            MoveWindow(
                                self.ov_wz_btn_pick_dest,
                                cx + cw - cp - p_w,
                                iy,
                                p_w,
                                row_h,
                                1,
                            );
                            iy += row_h + self.s(12);
                            let dh = measure_wrapped_h(
                                self.hwnd,
                                self.font_body,
                                &get_text(self.ov_wz_drive_help),
                                cw - cp * 2,
                            );
                            MoveWindow(self.ov_wz_drive_help, cx + cp, iy, cw - cp * 2, dh, 1);
                        }
                        OverviewView::BackupStep2 => {
                            let chk_w = cw - cp * 2;
                            let cfg_w = self
                                .btn_needed_w(
                                    self.btn_titles
                                        .get(&IDC_OV_BTN_CFG_VAULT)
                                        .map(String::as_str)
                                        .unwrap_or("Chọn mạng/tệp & Đặt mật khẩu..."),
                                    false,
                                    9,
                                    160,
                                )
                                .min(chk_w);
                            let (v_chk_tw, v_chk_th) = measure_text_px(
                                self.hwnd,
                                self.font_body,
                                &get_text(self.ov_chk_vault).replace("&&", "&"),
                            );
                            let same_row = chk_w >= cfg_w + v_chk_tw + self.s(30);
                            let inner_avail = (box_h - cp * 2).max(self.s(80));
                            let help_txt = get_text(self.ov_wz_content_help);
                            let chlp =
                                measure_wrapped_h(self.hwnd, self.font_small, &help_txt, chk_w);
                            let help_reserve = chlp.min(self.s(28)) + self.s(4);
                            let total_rows = if same_row { 6 } else { 7 };
                            let natural_h = (v_chk_th + self.s(4)).max(self.s(18));
                            let per_row = ((inner_avail - help_reserve) / total_rows)
                                .clamp(self.s(15), natural_h + self.s(3));
                            let item_h = (per_row - self.s(2)).max(v_chk_th + 2).min(per_row);
                            let row_gap = (per_row - item_h).max(1);
                            let btn_h = (item_h + self.s(4)).min(row_h);

                            for h_chk in [
                                self.ov_chk_drv,
                                self.ov_chk_net,
                                self.ov_chk_apps,
                                self.ov_chk_appdata,
                                self.ov_chk_path,
                            ] {
                                MoveWindow(h_chk, cx + cp, iy, chk_w, item_h, 1);
                                iy += item_h + row_gap;
                            }
                            if same_row {
                                MoveWindow(
                                    self.ov_chk_vault,
                                    cx + cp,
                                    iy,
                                    chk_w - cfg_w - self.s(8),
                                    item_h,
                                    1,
                                );
                                MoveWindow(
                                    self.ov_btn_cfg_vault,
                                    cx + cp + chk_w - cfg_w,
                                    iy - (btn_h - item_h) / 2,
                                    cfg_w,
                                    btn_h,
                                    1,
                                );
                                iy += btn_h.max(item_h) + row_gap;
                            } else {
                                MoveWindow(self.ov_chk_vault, cx + cp, iy, chk_w, item_h, 1);
                                iy += item_h + row_gap;
                                MoveWindow(
                                    self.ov_btn_cfg_vault,
                                    cx + cp + self.s(18),
                                    iy,
                                    cfg_w.min((chk_w - self.s(18)).max(self.s(120))),
                                    btn_h,
                                    1,
                                );
                                iy += btn_h + self.s(3);
                            }
                            let max_help_h = (y + box_h - cp / 2 - iy).max(0);
                            if max_help_h >= self.s(12) {
                                ShowWindow(self.ov_wz_content_help, SW_SHOW);
                                MoveWindow(
                                    self.ov_wz_content_help,
                                    cx + cp,
                                    iy,
                                    chk_w,
                                    chlp.min(max_help_h),
                                    1,
                                );
                            } else {
                                ShowWindow(self.ov_wz_content_help, SW_HIDE);
                            }
                        }
                        OverviewView::BackupStep3 => {
                            MoveWindow(
                                self.ov_wz_review_edit,
                                cx + cp,
                                iy,
                                cw - cp * 2,
                                (box_h - cp * 2).max(self.s(100)),
                                1,
                            );
                        }
                        _ => {}
                    }

                    let ny = y + box_h + nav_gap;
                    let hw = self.btn_needed_w(
                        self.btn_titles
                            .get(&IDC_OV_WZ_BTN_HOME)
                            .map(String::as_str)
                            .unwrap_or("Về Tổng quan"),
                        false,
                        12,
                        100,
                    );
                    let bw = self.btn_needed_w(
                        self.btn_titles
                            .get(&IDC_OV_WZ_BTN_BACK)
                            .map(String::as_str)
                            .unwrap_or("Quay lại"),
                        false,
                        12,
                        90,
                    );
                    let nw = self.btn_needed_w(
                        self.btn_titles
                            .get(&IDC_OV_WZ_BTN_NEXT)
                            .map(String::as_str)
                            .unwrap_or("Tiếp tục"),
                        true,
                        16,
                        130,
                    );
                    MoveWindow(self.ov_wz_btn_home, cx, ny, hw, row_h, 1);
                    MoveWindow(self.ov_wz_btn_next, cx + cw - nw, ny, nw, row_h, 1);
                    MoveWindow(
                        self.ov_wz_btn_back,
                        cx + cw - nw - gap - bw,
                        ny,
                        bw,
                        row_h,
                        1,
                    );
                }
                OverviewView::OpenedBackup => {
                    let mut y = cy;
                    let chg_w = self.btn_needed_w(
                        self.btn_titles
                            .get(&IDC_OV_OP_BTN_CHANGE)
                            .map(String::as_str)
                            .unwrap_or("Chọn bản khác"),
                        false,
                        10,
                        120,
                    );
                    let hm_w = self.btn_needed_w(
                        self.btn_titles
                            .get(&IDC_OV_OP_BTN_HOME)
                            .map(String::as_str)
                            .unwrap_or("Về Tổng quan"),
                        false,
                        10,
                        100,
                    );
                    MoveWindow(
                        self.ov_op_path_lbl,
                        cx,
                        y + self.s(4),
                        (cw - chg_w - hm_w - gap * 2).max(self.s(160)),
                        row_h,
                        1,
                    );
                    MoveWindow(
                        self.ov_op_btn_change,
                        cx + cw - hm_w - gap - chg_w,
                        y,
                        chg_w,
                        row_h,
                        1,
                    );
                    MoveWindow(self.ov_op_btn_home, cx + cw - hm_w, y, hm_w, row_h, 1);
                    y += row_h + self.s(8);

                    let help_h = measure_wrapped_h(
                        self.hwnd,
                        self.font_small,
                        &get_text(self.ov_op_help),
                        cw,
                    );
                    let bottom_btns_y = self.flow_row(
                        cx,
                        cy + ch - row_h * 2 - self.s(8),
                        cw,
                        row_h,
                        gap,
                        self.s(6),
                        &[
                            (self.ov_op_btn_start, IDC_OV_OP_BTN_START, true),
                            (self.ov_op_btn_go_drv, IDC_OV_OP_BTN_GO_DRV, false),
                            (self.ov_op_btn_go_app, IDC_OV_OP_BTN_GO_APP, false),
                            (self.ov_op_btn_go_appdata, IDC_OV_OP_BTN_GO_APPDATA, false),
                            (self.ov_op_btn_go_path, IDC_OV_OP_BTN_GO_PATH, false),
                            (self.ov_op_btn_open_vault, IDC_OV_OP_BTN_OPEN_VAULT, false),
                        ],
                    );
                    let used_bottom =
                        (bottom_btns_y - (cy + ch - row_h * 2 - self.s(8))) + self.s(10) + help_h;
                    let list_h = (cy + ch - y - used_bottom).max(self.s(110));
                    MoveWindow(self.ov_op_list, cx, y, cw, list_h, 1);
                    let c0 = (cw * 25 / 100).max(self.s(160));
                    let c1 = (cw * 12 / 100).max(self.s(76));
                    let c2 = (cw * 22 / 100).max(self.s(148));
                    let c3 = (cw - c0 - c1 - c2 - self.s(24)).max(self.s(200));
                    lv_set_col_w(self.ov_op_list, 0, c0);
                    lv_set_col_w(self.ov_op_list, 1, c1);
                    lv_set_col_w(self.ov_op_list, 2, c2);
                    lv_set_col_w(self.ov_op_list, 3, c3);
                    MoveWindow(self.ov_op_help, cx, y + list_h + self.s(6), cw, help_h, 1);
                    let _ = self.flow_row(
                        cx,
                        y + list_h + self.s(6) + help_h + self.s(6),
                        cw,
                        row_h,
                        gap,
                        self.s(6),
                        &[
                            (self.ov_op_btn_start, IDC_OV_OP_BTN_START, true),
                            (self.ov_op_btn_go_drv, IDC_OV_OP_BTN_GO_DRV, false),
                            (self.ov_op_btn_go_app, IDC_OV_OP_BTN_GO_APP, false),
                            (self.ov_op_btn_go_appdata, IDC_OV_OP_BTN_GO_APPDATA, false),
                            (self.ov_op_btn_go_path, IDC_OV_OP_BTN_GO_PATH, false),
                            (self.ov_op_btn_open_vault, IDC_OV_OP_BTN_OPEN_VAULT, false),
                        ],
                    );
                }
            }
        } else {
            // WinPE Rescue Layout
            let mut y = cy;
            let cp = self.s(12);
            let bk_win_w = self.btn_needed_w(
                self.btn_titles
                    .get(&IDC_OV_PE_BTN_BACK_WIN)
                    .map(String::as_str)
                    .unwrap_or("Chuyển về Windows"),
                false,
                10,
                140,
            );

            if self.partitions.is_empty() {
                let ah = measure_wrapped_h(
                    self.hwnd,
                    self.font_body,
                    &get_text(self.ov_pe_alert),
                    cw - cp * 2,
                );
                let card_h = cp + ah + self.s(12) + row_h + cp;
                self.cards.push(CardBox {
                    rect: RECT {
                        left: cx,
                        top: y,
                        right: cx + cw,
                        bottom: y + card_h,
                    },
                    bg: COL_WARN_BG,
                    border: COL_WARN_BD,
                });
                MoveWindow(self.ov_pe_alert, cx + cp, y + cp, cw - cp * 2, ah, 1);
                self.flow_row(
                    cx + cp,
                    y + cp + ah + self.s(10),
                    cw - cp * 2,
                    row_h,
                    gap,
                    self.s(6),
                    &[
                        (
                            self.ov_pe_btn_drvload_empty,
                            IDC_OV_PE_BTN_DRVLOAD_EMPTY,
                            true,
                        ),
                        (
                            self.ov_pe_btn_rescan_empty,
                            IDC_OV_PE_BTN_RESCAN_EMPTY,
                            false,
                        ),
                    ],
                );
                y += card_h + self.s(12);
                MoveWindow(self.ov_pe_btn_back_win, cx, y, bk_win_w, row_h, 1);
            } else {
                let rescan_w = self.btn_needed_w(
                    self.btn_titles
                        .get(&IDC_OV_PE_BTN_RESCAN)
                        .map(String::as_str)
                        .unwrap_or("Quét lại ổ đĩa"),
                    false,
                    10,
                    110,
                );
                let usb_w = self.btn_needed_w(
                    self.btn_titles
                        .get(&IDC_OV_PE_BTN_PICK_USB)
                        .map(String::as_str)
                        .unwrap_or("Chọn ổ USB..."),
                    false,
                    10,
                    110,
                );
                let (lw1, _) =
                    measure_text_px(self.hwnd, self.font_body, &get_text(self.ov_pe_lbl_part));
                let (lw2, _) =
                    measure_text_px(self.hwnd, self.font_body, &get_text(self.ov_pe_lbl_profile));
                let (lw3, _) =
                    measure_text_px(self.hwnd, self.font_body, &get_text(self.ov_pe_lbl_usb));
                let lbl_w = if narrow {
                    cw - cp * 2
                } else {
                    lw1.max(lw2).max(lw3) + self.s(14)
                };
                let mut ry = y + cp;

                if narrow {
                    MoveWindow(self.ov_pe_lbl_part, cx + cp, ry, lbl_w, self.s(18), 1);
                    ry += self.s(20);
                    MoveWindow(
                        self.ov_pe_combo_part,
                        cx + cp,
                        ry,
                        (cw - cp * 2 - rescan_w - gap).max(self.s(140)),
                        row_h + self.s(140),
                        1,
                    );
                    MoveWindow(
                        self.ov_pe_btn_rescan,
                        cx + cw - cp - rescan_w,
                        ry,
                        rescan_w,
                        row_h,
                        1,
                    );
                    ry += row_h + self.s(6);

                    MoveWindow(self.ov_pe_lbl_profile, cx + cp, ry, lbl_w, self.s(18), 1);
                    ry += self.s(20);
                    MoveWindow(
                        self.ov_pe_combo_profile,
                        cx + cp,
                        ry,
                        cw - cp * 2,
                        row_h + self.s(120),
                        1,
                    );
                    ry += row_h + self.s(6);

                    MoveWindow(self.ov_pe_lbl_usb, cx + cp, ry, lbl_w, self.s(18), 1);
                    ry += self.s(20);
                    MoveWindow(
                        self.ov_pe_combo_usb,
                        cx + cp,
                        ry,
                        (cw - cp * 2 - usb_w - gap).max(self.s(140)),
                        row_h + self.s(120),
                        1,
                    );
                    MoveWindow(
                        self.ov_pe_btn_pick_usb,
                        cx + cw - cp - usb_w,
                        ry,
                        usb_w,
                        row_h,
                        1,
                    );
                    ry += row_h + self.s(8);
                } else {
                    MoveWindow(
                        self.ov_pe_lbl_part,
                        cx + cp,
                        ry + self.s(4),
                        lbl_w,
                        row_h,
                        1,
                    );
                    MoveWindow(
                        self.ov_pe_combo_part,
                        cx + cp + lbl_w + gap,
                        ry,
                        (cw - cp * 2 - lbl_w - rescan_w - gap * 2).max(self.s(180)),
                        row_h + self.s(140),
                        1,
                    );
                    MoveWindow(
                        self.ov_pe_btn_rescan,
                        cx + cw - cp - rescan_w,
                        ry,
                        rescan_w,
                        row_h,
                        1,
                    );
                    ry += row_h + self.s(6);

                    MoveWindow(
                        self.ov_pe_lbl_profile,
                        cx + cp,
                        ry + self.s(4),
                        lbl_w,
                        row_h,
                        1,
                    );
                    MoveWindow(
                        self.ov_pe_combo_profile,
                        cx + cp + lbl_w + gap,
                        ry,
                        (cw - cp * 2 - lbl_w - gap).max(self.s(180)),
                        row_h + self.s(120),
                        1,
                    );
                    ry += row_h + self.s(6);

                    MoveWindow(self.ov_pe_lbl_usb, cx + cp, ry + self.s(4), lbl_w, row_h, 1);
                    MoveWindow(
                        self.ov_pe_combo_usb,
                        cx + cp + lbl_w + gap,
                        ry,
                        (cw - cp * 2 - lbl_w - usb_w - gap * 2).max(self.s(180)),
                        row_h + self.s(120),
                        1,
                    );
                    MoveWindow(
                        self.ov_pe_btn_pick_usb,
                        cx + cw - cp - usb_w,
                        ry,
                        usb_w,
                        row_h,
                        1,
                    );
                    ry += row_h + self.s(8);
                }

                let ph = measure_wrapped_h(
                    self.hwnd,
                    self.font_bold,
                    &get_text(self.ov_pe_pair_banner),
                    cw - cp * 2,
                );
                MoveWindow(self.ov_pe_pair_banner, cx + cp, ry, cw - cp * 2, ph, 1);
                ry += ph + cp;

                self.cards.push(CardBox {
                    rect: RECT {
                        left: cx,
                        top: y,
                        right: cx + cw,
                        bottom: ry,
                    },
                    bg: COL_BG_SURFACE,
                    border: COL_BORDER,
                });
                y = ry + self.s(10);

                let actions_end_y = self.flow_row(
                    cx + cp,
                    y + cp,
                    cw - cp * 2,
                    row_h + self.s(4),
                    gap,
                    self.s(8),
                    &[
                        (self.ov_pe_btn_exp_drv, IDC_OV_PE_BTN_EXP_DRV, true),
                        (self.ov_pe_btn_add_drv, IDC_OV_PE_BTN_ADD_DRV, false),
                        (self.ov_pe_btn_exp_cfg, IDC_OV_PE_BTN_EXP_CFG, false),
                        (self.ov_pe_btn_drvload, IDC_OV_PE_BTN_DRVLOAD, false),
                    ],
                );
                let help_h = measure_wrapped_h(
                    self.hwnd,
                    self.font_small,
                    &get_text(self.ov_pe_help),
                    cw - cp * 2,
                );
                MoveWindow(
                    self.ov_pe_help,
                    cx + cp,
                    actions_end_y + self.s(8),
                    cw - cp * 2,
                    help_h,
                    1,
                );
                let act_card_bottom = actions_end_y + self.s(8) + help_h + cp;
                self.cards.push(CardBox {
                    rect: RECT {
                        left: cx,
                        top: y,
                        right: cx + cw,
                        bottom: act_card_bottom,
                    },
                    bg: COL_BG_SURFACE,
                    border: COL_BORDER,
                });

                MoveWindow(
                    self.ov_pe_btn_back_win,
                    cx,
                    act_card_bottom + self.s(10),
                    bk_win_w,
                    row_h,
                    1,
                );
            }
        }
    }
}
