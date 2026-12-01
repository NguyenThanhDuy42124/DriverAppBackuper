use super::*;

pub fn selected_partition_root(st: &AppUiState) -> Option<String> {
    let idx = unsafe { combo_cur_sel(st.ov_pe_combo_part) };
    if idx >= 0 {
        st.partitions
            .get(idx as usize)
            .map(|p| p.drive_root.clone())
    } else {
        None
    }
}

pub fn selected_target_profile(st: &AppUiState) -> Option<(String, String)> {
    let pidx = unsafe { combo_cur_sel(st.ov_pe_combo_part) };
    if pidx < 0 {
        return None;
    }
    let part = st.partitions.get(pidx as usize)?;
    let uidx = unsafe { combo_cur_sel(st.ov_pe_combo_profile) };
    if uidx >= 0 {
        if let Some(prof) = part.user_profiles.get(uidx as usize) {
            return Some((prof.username.clone(), prof.profile_dir.clone()));
        }
    }
    None
}

pub unsafe fn switch_tab(st: &mut AppUiState, tab_idx: usize) {
    let clamped = tab_idx.min(4);
    SendMessageW(st.tab_ctrl, TCM_SETCURSEL, clamped, 0);
    st.active_tab = clamped;
    st.show_active_tab();
    st.layout();
}

pub unsafe fn trigger_scan_drives(st: &mut AppUiState) {
    st.set_status(
        StatusTone::Info,
        "Đang quét ổ đĩa Windows và USB...",
        Some(20),
        None,
    );
    st.spawn_task(|tx, _| {
        let parts = discover_windows_partitions(false);
        let drives = list_storage_drives();
        let _ = tx.send(WorkerEvent::DrivesLoaded(parts, drives));
    });
}

pub unsafe fn trigger_drvload(st: &mut AppUiState) {
    let filter: Vec<u16> = "Driver INF (*.inf)\0*.inf\0All (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let initial_f6 = st.storage_f6_dir.as_deref().filter(|p| p.is_dir());
    if let Some(inf) = pick_open_file_in_dir(
        st.hwnd,
        "Chọn tệp .inf của ổ đĩa hoặc mạng để nạp vào phiên cứu hộ (Drvload)",
        &filter,
        initial_f6,
    ) {
        st.set_status(
            StatusTone::Info,
            "Đang nạp driver bằng Drvload...",
            Some(35),
            None,
        );
        st.spawn_task(
            move |tx, logger| match run_drvload(&[PathBuf::from(inf)], &logger) {
                Ok(res) => {
                    let _ = tx.send(WorkerEvent::DrvloadDone(format!(
                        "Drvload: thành công {}, lỗi {}\r\n{}",
                        res.loaded_count,
                        res.failed_count,
                        res.messages.join("\r\n")
                    )));
                    let parts = discover_windows_partitions(false);
                    let drives = list_storage_drives();
                    let _ = tx.send(WorkerEvent::DrivesLoaded(parts, drives));
                }
                Err(e) => {
                    let _ = tx.send(WorkerEvent::Error(e, Some(RetryAction::ScanDrives)));
                }
            },
        );
    }
}

pub unsafe fn execute_retry_action(st: &mut AppUiState, act: RetryAction) {
    match act {
        RetryAction::ScanDrives => trigger_scan_drives(st),
        RetryAction::ScanDrivers => on_command(st, IDC_DRV_BTN_SCAN, 0),
        RetryAction::LoadApps => on_command(st, IDC_APP_BTN_LOAD, 0),
        RetryAction::SearchScoop(q) => {
            set_text(st.app_edit_scoop_q, &q);
            on_command(st, IDC_APP_BTN_SCOOP_SEARCH, 0);
        }
        RetryAction::FullBackup(req) => run_full_backup_task(st, req),
        RetryAction::DismExport { root, out_dir } => {
            st.set_status(
                StatusTone::Info,
                "Đang thử lại xuất driver từ bản Windows (DISM)...",
                Some(25),
                None,
            );
            st.spawn_task(move |tx, logger| {
                match dism_export_with_elevation_if_needed(
                    Path::new(&root),
                    Path::new(&out_dir),
                    &logger,
                ) {
                    Ok(res) => {
                        let _ = tx.send(WorkerEvent::DismDone(format!(
                            "Đã xuất {} driver sang {}\r\n{}",
                            res.driver_count, res.output_dir, res.output_log
                        )));
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Error(
                            e,
                            Some(RetryAction::DismExport { root, out_dir }),
                        ));
                    }
                }
            });
        }
    }
}

pub unsafe fn run_full_backup_task(st: &mut AppUiState, req: FullBackupRequest) {
    if st.usb_candidates.len() > 1 {
        let norm_dest = req.output_root.to_ascii_lowercase();
        let matched = st
            .usb_candidates
            .iter()
            .find(|c| norm_dest.starts_with(&c.drive_root.to_ascii_lowercase()));
        let drive_desc = if let Some(c) = matched {
            format!(
                "{} [{} | Serial {}]",
                c.drive_root,
                if c.label.is_empty() {
                    "Không nhãn"
                } else {
                    &c.label
                },
                if c.volume_serial.is_empty() {
                    "?"
                } else {
                    &c.volume_serial
                }
            )
        } else {
            req.output_root.clone()
        };
        if !msg_confirm(
            st.hwnd,
            "Xác nhận ổ USB & đường dẫn sao lưu",
            &format!(
                "Hiện phát hiện {} ổ/ứng viên lưu backup. Xác nhận ghi bản sao lưu vào đúng vị trí:\n{}\n(Thiết bị: {})",
                st.usb_candidates.len(),
                req.output_root,
                drive_desc
            ),
        ) {
            return;
        }
    }

    let probe = probe_directory_writable(Path::new(&req.output_root));
    if !probe.writable {
        msg_err(st.hwnd, "Thư mục đích bị khóa ghi", &probe.guidance);
        return;
    }

    if req.include_app_data && !ensure_zalo_ready_or_abort(st.hwnd, &req.selected_app_data) {
        return;
    }

    if req.include_secrets_vault
        && (req.vault_password.as_deref().unwrap_or("").is_empty()
            || (req.selected_wifi_profiles.is_empty() && req.selected_ssh_files.is_empty()))
    {
        msg_err(
            st.hwnd,
            "Thiếu cấu hình gói mã hóa",
            "Bạn đã tích Gói mã hóa Wi-Fi & SSH nhưng chưa chọn mạng/tệp hoặc chưa đặt mật khẩu.\nHãy quay lại Bước 2 và bấm 'Chọn mạng/tệp & Đặt mật khẩu...'.",
        );
        return;
    }

    if let Some(rec) =
        build_recent_selection_for_dest(Path::new(&req.output_root), &st.storage_drives)
    {
        let _ = save_recent_usb_selection(&rec);
        st.recent_usb = Some(rec);
    }

    let profile_for_fallback = selected_target_profile(st)
        .map(|(_, p)| PathBuf::from(p))
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default"));
    st.set_status(
        StatusTone::Info,
        "Đang tạo bản sao lưu sang thư mục đích...",
        Some(15),
        None,
    );
    st.spawn_task(move |tx, logger| {
        let mut req_mut = req.clone();
        if req_mut.include_apps && req_mut.selected_apps.is_empty() {
            if let Ok(list) = crate::apps::list_installed_apps(&logger) {
                req_mut.selected_apps = list;
            }
        }
        if req_mut.include_app_data && req_mut.selected_app_data.is_empty() {
            req_mut.selected_app_data = scan_app_data_presets(&profile_for_fallback)
                .into_iter()
                .filter(|c| c.exists)
                .collect();
        }
        match create_full_backup_bundle(req_mut, &logger) {
            Ok(sum) => {
                let headline = if sum.partial_success {
                    "Sao lưu hoàn tất một phần!"
                } else {
                    "Đã tạo bản sao lưu thành công!"
                };
                let vault_note = if sum.vault_saved {
                    format!(
                        " | Gói mã hóa: {} Wi-Fi, {} SSH",
                        sum.vault_wifi_count, sum.vault_ssh_count
                    )
                } else {
                    String::new()
                };
                let msg = format!(
                    "{headline}\r\nThư mục: {}\r\n- Driver: {} | Cứu mạng: {} | Ứng dụng: {} danh sách / {} bộ cài offline | Dữ liệu app: {} thành công / {} lỗi | PATH: {}{vault_note}\r\n{}",
                    sum.bundle_dir,
                    sum.drivers_exported,
                    sum.network_exported,
                    sum.apps_saved,
                    sum.app_installers_saved,
                    sum.app_data_saved,
                    sum.app_data_failed,
                    if sum.path_saved { "Có" } else { "Không" },
                    sum.warnings.join("\r\n")
                );
                let _ = tx.send(WorkerEvent::BundleCreated(
                    sum.bundle_dir,
                    msg,
                    sum.partial_success,
                ));
            }
            Err(e) => {
                let _ = tx.send(WorkerEvent::Error(e, Some(RetryAction::FullBackup(req))));
            }
        }
    });
}

pub unsafe fn handle_overview_command(st: &mut AppUiState, id: i32, code: u32) -> bool {
    match id {
        IDC_COMBO_LANG if code == CBN_SELCHANGE => {
            st.lang = if combo_cur_sel(st.combo_lang) == 1 {
                Lang::En
            } else {
                Lang::Vi
            };
            st.apply_language();
            st.layout();
        }
        IDC_COMBO_MODE if code == CBN_SELCHANGE => {
            st.force_winpe_view = combo_cur_sel(st.combo_mode) == 1;
            st.refresh_sys_banner();
            st.show_active_tab();
            st.layout();
        }
        IDC_BTN_ADMIN => {
            if let Err(e) = relaunch_as_admin() {
                msg_err(st.hwnd, "Quyền quản trị (UAC)", &e);
            } else {
                PostQuitMessage(0);
            }
        }
        IDC_BTN_OPEN_OUTPUT => {
            if !st.output_dir.is_empty() {
                if let Err(e) = open_folder_safe(Path::new(&st.output_dir)) {
                    msg_err(st.hwnd, "FastRestore", &e);
                }
            }
        }
        IDC_FOOTER_BTN_RETRY => {
            if let Some(act) = st.last_retry.clone() {
                execute_retry_action(st, act);
            }
        }
        IDC_FOOTER_BTN_TOGGLE => {
            st.log_expanded = !st.log_expanded;
            let txt = if st.log_expanded {
                st.tr("Ẩn chi tiết (-)", "Hide details (-)").to_string()
            } else {
                st.tr("Xem chi tiết (+)", "Show details (+)").to_string()
            };
            st.set_btn_text(IDC_FOOTER_BTN_TOGGLE, st.footer_btn_toggle, &txt);
            st.layout();
        }

        // Overview Home & Backup Wizard
        IDC_OV_HOME_BTN_BACKUP => {
            st.ov_view = OverviewView::BackupStep1;
            st.sync_dom_from_wizard_checks();
            st.refresh_overview_dynamic_text();
            st.show_active_tab();
            st.layout();
        }
        IDC_OV_HOME_BTN_RESTORE | IDC_OV_OP_BTN_CHANGE => {
            if let Some(dir) = pick_folder(
                st.hwnd,
                "Chọn thư mục bản sao lưu (FastRestore_Backup hoặc thư mục backup cũ)",
            ) {
                st.set_status(
                    StatusTone::Info,
                    "Đang kiểm tra nội dung bản sao lưu...",
                    Some(25),
                    None,
                );
                st.spawn_task(move |tx, logger| {
                    match inspect_backup_bundle(Path::new(&dir), &logger) {
                        Ok(info) => {
                            let _ = tx.send(WorkerEvent::BundleInspected(Box::new(info)));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        IDC_OV_HOME_BTN_WINPE => {
            st.force_winpe_view = true;
            combo_set_sel(st.combo_mode, 1);
            st.refresh_sys_banner();
            st.show_active_tab();
            st.layout();
        }
        IDC_OV_PE_BTN_BACK_WIN => {
            st.force_winpe_view = false;
            st.ov_view = OverviewView::Home;
            combo_set_sel(st.combo_mode, 0);
            st.refresh_sys_banner();
            st.show_active_tab();
            st.layout();
        }
        IDC_OV_WZ_COMBO_DRIVE if code == CBN_SELCHANGE => {
            let sel = combo_cur_sel(st.ov_wz_combo_drive);
            if sel >= 0 {
                if let Some(c) = st.usb_candidates.get(sel as usize) {
                    st.backup_dest_dir = c.suggested_backup_dir.clone();
                    set_text(st.ov_wz_edit_dest, &st.backup_dest_dir);
                    st.refresh_overview_dynamic_text();
                    st.layout();
                } else if let Some(d) = st.storage_drives.get(sel as usize) {
                    let p = format!("{}FastRestore_Backups", d.drive_root);
                    st.backup_dest_dir = p.clone();
                    set_text(st.ov_wz_edit_dest, &p);
                    st.refresh_overview_dynamic_text();
                    st.layout();
                }
            }
        }
        IDC_OV_WZ_EDIT_DEST if code == EN_CHANGE => {
            st.backup_dest_dir = get_text(st.ov_wz_edit_dest).trim().to_string();
            st.refresh_overview_dynamic_text();
        }
        IDC_OV_WZ_BTN_PICK_DEST => {
            if let Some(dir) = pick_folder(st.hwnd, "Chọn thư mục USB / ổ đĩa lưu bản sao lưu")
            {
                st.backup_dest_dir = dir.clone();
                set_text(st.ov_wz_edit_dest, &dir);
                st.set_output_dir(dir);
                st.refresh_overview_dynamic_text();
                st.layout();
            }
        }
        IDC_OV_WZ_BTN_HOME | IDC_OV_OP_BTN_HOME => {
            st.ov_view = OverviewView::Home;
            st.show_active_tab();
            st.layout();
        }
        IDC_OV_WZ_BTN_BACK => {
            match st.ov_view {
                OverviewView::BackupStep1 => st.ov_view = OverviewView::Home,
                OverviewView::BackupStep2 => {
                    st.sync_wizard_checks_from_dom();
                    st.ov_view = OverviewView::BackupStep1;
                }
                OverviewView::BackupStep3 => {
                    st.sync_dom_from_wizard_checks();
                    st.ov_view = OverviewView::BackupStep2;
                }
                _ => {}
            }
            st.refresh_overview_dynamic_text();
            st.show_active_tab();
            st.layout();
        }
        IDC_OV_WZ_BTN_NEXT => match st.ov_view {
            OverviewView::BackupStep1 => {
                let dest = get_text(st.ov_wz_edit_dest).trim().to_string();
                if dest.is_empty() {
                    msg_err(
                        st.hwnd,
                        "Chọn ổ đích",
                        "Hãy chọn ổ USB hoặc thư mục đích để lưu bản sao lưu.",
                    );
                    return true;
                }
                st.backup_dest_dir = dest;
                st.sync_dom_from_wizard_checks();
                st.ov_view = OverviewView::BackupStep2;
                st.refresh_overview_dynamic_text();
                st.show_active_tab();
                st.layout();
            }
            OverviewView::BackupStep2 => {
                st.sync_wizard_checks_from_dom();
                if !st.chk_state.iter().any(|&b| b) && !st.chk_vault {
                    msg_err(
                        st.hwnd,
                        "Chọn nội dung",
                        "Hãy chọn ít nhất 1 nội dung cần sao lưu.",
                    );
                    return true;
                }
                if st.chk_vault
                    && (st
                        .vault_password
                        .as_ref()
                        .map(|p| p.is_empty())
                        .unwrap_or(true)
                        || (st.selected_wifi_profiles.is_empty()
                            && st.selected_ssh_files.is_empty()))
                {
                    msg_err(
                        st.hwnd,
                        "Cấu hình gói mã hóa",
                        "Bạn đã tích Gói mã hóa Wi-Fi & SSH. Hãy bấm 'Chọn mạng/tệp & Đặt mật khẩu...' để chọn mục và đặt mật khẩu trước khi tiếp tục.",
                    );
                    return true;
                }
                st.ov_view = OverviewView::BackupStep3;
                st.refresh_overview_dynamic_text();
                st.show_active_tab();
                st.layout();
            }
            OverviewView::BackupStep3 => {
                let dest = st.backup_dest_dir.trim().to_string();
                let selected_app_data: Vec<AppDataSourceCandidate> =
                    if st.ad_checked_candidates.is_empty() {
                        st.ad_candidates
                            .iter()
                            .filter(|c| c.exists)
                            .cloned()
                            .collect()
                    } else {
                        st.ad_candidates
                            .iter()
                            .filter(|c| c.exists && st.ad_checked_candidates.contains(&c.id))
                            .cloned()
                            .collect()
                    };
                let src_user = st
                    .system_info
                    .as_ref()
                    .map(|s| s.username.clone())
                    .unwrap_or_default();
                let src_part = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
                let vault_pw = if st.chk_vault {
                    st.vault_password.as_ref().map(|z| z.to_string())
                } else {
                    None
                };
                let (v_wifi, v_ssh) = if st.chk_vault {
                    (
                        st.selected_wifi_profiles.clone(),
                        st.selected_ssh_files.clone(),
                    )
                } else {
                    (Vec::new(), Vec::new())
                };
                let req = FullBackupRequest {
                    output_root: dest,
                    include_drivers: st.chk_state[0],
                    include_network_rescue: st.chk_state[1],
                    include_apps: st.chk_state[2],
                    include_app_data: st.chk_state[3],
                    include_path: st.chk_state[4],
                    include_secrets_vault: st.chk_vault,
                    selected_driver_infs: st.selected_driver_infs.iter().cloned().collect(),
                    selected_apps: if st.selected_app_ids.is_empty() {
                        st.apps.clone()
                    } else {
                        st.apps
                            .iter()
                            .filter(|a| st.selected_app_ids.contains(&a.id))
                            .cloned()
                            .collect()
                    },
                    selected_app_data,
                    selected_wifi_profiles: v_wifi,
                    selected_ssh_files: v_ssh,
                    vault_password: vault_pw,
                    source_username: src_user,
                    source_partition: src_part,
                };
                run_full_backup_task(st, req);
            }
            _ => {}
        },

        // Opened Backup actions
        IDC_OV_OP_BTN_START => {
            let first_tab = if st.opened_restore_picks[0] || st.opened_restore_picks[1] {
                Some(1)
            } else if st.opened_restore_picks[2] {
                Some(2)
            } else if st.opened_restore_picks[3] {
                Some(3)
            } else if st.opened_restore_picks[4] {
                Some(4)
            } else if st.opened_restore_picks[5] {
                Some(5)
            } else {
                None
            };
            match first_tab {
                Some(1) => on_command(st, IDC_OV_OP_BTN_GO_DRV, 0),
                Some(2) => on_command(st, IDC_OV_OP_BTN_GO_APP, 0),
                Some(3) => on_command(st, IDC_OV_OP_BTN_GO_APPDATA, 0),
                Some(4) => on_command(st, IDC_OV_OP_BTN_GO_PATH, 0),
                Some(5) => on_command(st, IDC_OV_OP_BTN_OPEN_VAULT, 0),
                _ => msg_err(
                    st.hwnd,
                    "Khôi phục",
                    "Hãy tích chọn ít nhất 1 phần cần khôi phục.",
                ),
            }
        }
        IDC_OV_OP_BTN_GO_DRV => {
            switch_tab(st, 1);
            if st.drivers.is_empty() {
                on_command(st, IDC_DRV_BTN_SCAN, 0);
            }
        }
        IDC_OV_OP_BTN_GO_APP => {
            switch_tab(st, 2);
            if let Some(mp) = st
                .bundle_inspect
                .as_ref()
                .and_then(|b| b.apps_manifest_path.clone())
            {
                st.set_status(
                    StatusTone::Info,
                    "Đang nạp danh sách ứng dụng từ bản sao lưu...",
                    Some(25),
                    None,
                );
                st.spawn_task(move |tx, logger| {
                    match load_app_backup_and_compare(Path::new(&mp), &logger) {
                        Ok(r) => {
                            let _ = tx.send(WorkerEvent::AppsLoaded(
                                r.apps,
                                Some(r.manifest_path),
                                r.notice,
                            ));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        IDC_OV_OP_BTN_GO_APPDATA => {
            switch_tab(st, 3);
            if let Some(adm) = st
                .bundle_inspect
                .as_ref()
                .and_then(|b| b.app_data_manifest_path.clone())
            {
                let profile = std::env::var_os("USERPROFILE")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default"));
                st.spawn_task(move |tx, _| {
                    match load_app_data_manifest(Path::new(&adm), &profile) {
                        Ok((manifest, previews)) => {
                            let _ = tx.send(WorkerEvent::AppDataPreviewLoaded(
                                Box::new(manifest),
                                previews,
                            ));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        IDC_OV_OP_BTN_GO_PATH => {
            switch_tab(st, 4);
            if let Some(pp) = st
                .bundle_inspect
                .as_ref()
                .and_then(|b| b.path_backup_path.clone())
            {
                let scope = st.path_scope.clone();
                st.spawn_task(move |tx, _| match load_path_backup(Path::new(&pp)) {
                    Ok(bk) => {
                        let prev = preview_path_restore(scope, &bk).ok();
                        let _ = tx.send(WorkerEvent::BackupPathLoaded(bk, prev));
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Error(e, None));
                    }
                });
            }
        }
        IDC_OV_CHK_VAULT => {
            let want = is_checked(st.ov_chk_vault);
            if want {
                let configured = st
                    .vault_password
                    .as_ref()
                    .map(|p| !p.is_empty())
                    .unwrap_or(false)
                    && (!st.selected_wifi_profiles.is_empty() || !st.selected_ssh_files.is_empty());
                if configured {
                    st.chk_vault = true;
                    EnableWindow(st.ov_btn_cfg_vault, 1);
                } else if let Some(sel) = prompt_vault_setup_dialog(
                    st.hwnd,
                    &st.selected_wifi_profiles,
                    &st.selected_ssh_files,
                    st.sample_wifi_profiles.as_deref(),
                    st.sample_ssh_files.as_deref(),
                ) {
                    st.selected_wifi_profiles = sel.wifi_profiles;
                    st.selected_ssh_files = sel.ssh_files;
                    st.vault_password = Some(sel.password);
                    st.chk_vault = true;
                    EnableWindow(st.ov_btn_cfg_vault, 1);
                } else {
                    st.chk_vault = false;
                    set_checked(st.ov_chk_vault, false);
                    EnableWindow(st.ov_btn_cfg_vault, 0);
                }
            } else {
                st.chk_vault = false;
                EnableWindow(st.ov_btn_cfg_vault, 0);
            }
            st.refresh_overview_dynamic_text();
            if st.chk_vault {
                SetFocus(st.ov_btn_cfg_vault);
            } else {
                SetFocus(st.ov_chk_vault);
            }
        }
        IDC_OV_BTN_CFG_VAULT => {
            if let Some(sel) = prompt_vault_setup_dialog(
                st.hwnd,
                &st.selected_wifi_profiles,
                &st.selected_ssh_files,
                st.sample_wifi_profiles.as_deref(),
                st.sample_ssh_files.as_deref(),
            ) {
                st.selected_wifi_profiles = sel.wifi_profiles;
                st.selected_ssh_files = sel.ssh_files;
                st.vault_password = Some(sel.password);
                st.chk_vault = true;
                set_checked(st.ov_chk_vault, true);
                EnableWindow(st.ov_btn_cfg_vault, 1);
                st.refresh_overview_dynamic_text();
            }
            SetFocus(st.ov_btn_cfg_vault);
        }
        IDC_OV_OP_BTN_OPEN_VAULT => {
            let default_v = st
                .bundle_inspect
                .as_ref()
                .and_then(|b| b.secrets_vault_path.clone())
                .map(PathBuf::from);
            let target_prof = selected_target_profile(st).map(|(_, p)| PathBuf::from(p));
            if let Some(summary) = open_vault_interactive_flow(
                st.hwnd,
                st.is_winpe_view(),
                default_v.as_deref(),
                target_prof.as_deref(),
                &st.logger,
            ) {
                st.set_status(StatusTone::Ready, &summary, Some(100), None);
            }
        }

        // WinPE actions
        IDC_OV_PE_COMBO_PART if code == CBN_SELCHANGE => {
            st.render_profiles_for_selected_partition();
        }
        IDC_OV_PE_COMBO_PROFILE if code == CBN_SELCHANGE => st.update_winpe_pair_banner(),
        IDC_OV_PE_COMBO_USB if code == CBN_SELCHANGE => {
            let pe_dests: Vec<String> = st
                .storage_drives
                .iter()
                .filter(|d| !d.is_system_drive || d.is_removable)
                .map(|d| format!("{}FastRestore_USB", d.drive_root))
                .collect();
            let sel = combo_cur_sel(st.ov_pe_combo_usb);
            if sel >= 0 {
                if let Some(dir) = pe_dests.get(sel as usize) {
                    st.winpe_usb_dir = dir.clone();
                    st.update_winpe_pair_banner();
                }
            }
        }
        IDC_OV_PE_BTN_RESCAN | IDC_OV_PE_BTN_RESCAN_EMPTY => trigger_scan_drives(st),
        IDC_OV_PE_BTN_DRVLOAD | IDC_OV_PE_BTN_DRVLOAD_EMPTY | IDC_DRV_BTN_DRVLOAD => {
            trigger_drvload(st);
        }
        IDC_OV_PE_BTN_PICK_USB => {
            if let Some(dir) = pick_folder(st.hwnd, "Chọn thư mục trên ổ USB lưu bản sao lưu")
            {
                st.winpe_usb_dir = dir.clone();
                st.set_output_dir(dir);
                st.update_winpe_pair_banner();
            }
        }
        IDC_OV_PE_BTN_EXP_DRV => {
            let Some(root) = selected_partition_root(st) else {
                msg_err(st.hwnd, "WinPE", "Hãy chọn bản Windows cần cứu trước.");
                return true;
            };
            let out_dir = if !st.winpe_usb_dir.is_empty() {
                let sub = Path::new(&st.winpe_usb_dir).join("drivers_winpe");
                sub.to_string_lossy().to_string()
            } else if let Some(d) = pick_folder(st.hwnd, "Chọn thư mục trên USB lưu driver")
            {
                d
            } else {
                return true;
            };
            st.set_output_dir(out_dir.clone());
            st.set_status(
                StatusTone::Info,
                "Đang xuất driver từ bản Windows sang USB (DISM)...",
                Some(25),
                None,
            );
            let retry_root = root.clone();
            let retry_out = out_dir.clone();
            st.spawn_task(move |tx, logger| {
                match dism_export_with_elevation_if_needed(
                    Path::new(&root),
                    Path::new(&out_dir),
                    &logger,
                ) {
                    Ok(res) => {
                        let _ = tx.send(WorkerEvent::DismDone(format!(
                            "Đã xuất {} driver từ {} về {}\r\n{}",
                            res.driver_count, res.target_image, res.output_dir, res.output_log
                        )));
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Error(
                            e,
                            Some(RetryAction::DismExport {
                                root: retry_root,
                                out_dir: retry_out,
                            }),
                        ));
                    }
                }
            });
        }
        IDC_OV_PE_BTN_ADD_DRV => {
            let Some(root) = selected_partition_root(st) else {
                msg_err(st.hwnd, "WinPE", "Hãy chọn bản Windows cần cứu trước.");
                return true;
            };
            if let Some(src_dir) = pick_folder(
                st.hwnd,
                "Chọn thư mục chứa file .inf trên USB để cài vào Windows",
            ) {
                st.set_status(
                    StatusTone::Info,
                    "Đang thêm driver vào Windows trên ổ đĩa (DISM)...",
                    Some(25),
                    None,
                );
                st.spawn_task(move |tx, logger| {
                    match dism_inject_with_elevation_if_needed(
                        Path::new(&root),
                        Path::new(&src_dir),
                        &logger,
                    ) {
                        Ok(res) => {
                            let _ = tx.send(WorkerEvent::DismDone(format!(
                                "DISM Add-Driver ({}): thêm {}, lỗi {}\r\n{}",
                                res.target_image, res.added_count, res.failed_count, res.output_log
                            )));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        IDC_OV_PE_BTN_EXP_CFG => {
            let Some(root) = selected_partition_root(st) else {
                msg_err(st.hwnd, "WinPE", "Hãy chọn bản Windows cần cứu trước.");
                return true;
            };
            let (sel_user, sel_prof_dir) = selected_target_profile(st).unwrap_or_default();
            let out_dir = if !st.winpe_usb_dir.is_empty() {
                st.winpe_usb_dir.clone()
            } else if let Some(d) = pick_folder(
                st.hwnd,
                &format!("Chọn USB lưu dữ liệu của {root} ({sel_user})"),
            ) {
                d
            } else {
                return true;
            };
            st.set_output_dir(out_dir.clone());
            st.set_status(
                StatusTone::Info,
                "Đang trích xuất App, Dữ liệu app & PATH sang USB...",
                Some(25),
                None,
            );
            st.spawn_task(move |tx, logger| {
                let res = backup_offline_hives_with_elevation_if_needed(
                    Path::new(&root),
                    &sel_user,
                    Path::new(&out_dir),
                    &logger,
                );
                match res {
                    Ok(r) => {
                        let mut ad_note = String::new();
                        if !sel_prof_dir.is_empty() {
                            let cands: Vec<_> = scan_app_data_presets(Path::new(&sel_prof_dir))
                                .into_iter()
                                .filter(|c| c.exists)
                                .collect();
                            if !cands.is_empty() {
                                let ad_out = Path::new(&out_dir).join("app-data");
                                if let Ok(adr) =
                                    backup_app_data(&cands, &ad_out, &sel_user, &root, &logger)
                                {
                                    ad_note = format!(
                                        "\r\n- Dữ liệu app: {} mục ({})",
                                        adr.copied_items, adr.manifest_path
                                    );
                                }
                            }
                        }
                        let _ = tx.send(WorkerEvent::OfflineHivesDone(format!(
                            "Đã trích xuất từ {} ({}) — Hồ sơ '{}':\r\n- Ứng dụng: {} mục ({:?})\r\n- PATH: {} mục ({:?}){ad_note}\r\nGhi chú: Cài lại ứng dụng & cập nhật PATH sau khi boot vào Windows.",
                            r.target_image,
                            r.active_control_set,
                            r.selected_username,
                            r.apps_count,
                            r.apps_manifest_path,
                            r.path_entries_count,
                            r.path_backup_path
                        )));
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Error(e, None));
                    }
                }
            });
        }
        _ => return false,
    }
    true
}
