use super::*;

pub unsafe fn handle_tab_command(st: &mut AppUiState, id: i32, code: u32) {
    match id {
        // Tab 1 Drivers
        IDC_DRV_EDIT_SEARCH if code == EN_CHANGE => {
            st.render_drivers();
            st.layout();
        }
        IDC_DRV_COMBO_FILTER if code == CBN_SELCHANGE => {
            st.render_drivers();
            st.layout();
        }
        IDC_DRV_COMBO_SCOPE if code == CBN_SELCHANGE => {
            combo_set_sel(st.drv_combo_filter, 0);
            st.render_drivers();
            st.layout();
        }
        IDC_DRV_BTN_SCAN => {
            st.set_status(
                StatusTone::Info,
                "Đang quét thiết bị (SetupAPI) và Driver Store (pnputil)...",
                Some(25),
                None,
            );
            st.spawn_task(|tx, logger| match list_driver_snapshot(&logger) {
                Ok(snap) => {
                    let _ = tx.send(WorkerEvent::DriversLoaded(snap));
                }
                Err(e) => {
                    let _ = tx.send(WorkerEvent::Error(e, Some(RetryAction::ScanDrivers)));
                }
            });
        }
        IDC_DRV_BTN_SEL_ALL => {
            for &idx in &st.visible_driver_indices {
                if let Some(row) = st.driver_rows.get(idx) {
                    if row.is_third_party && !row.published_inf.is_empty() {
                        st.selected_driver_infs
                            .insert(row.published_inf.to_ascii_lowercase());
                    }
                }
            }
            st.render_drivers();
            st.layout();
        }
        IDC_DRV_BTN_UNSEL => {
            for &idx in &st.visible_driver_indices {
                if let Some(row) = st.driver_rows.get(idx) {
                    let k = row.published_inf.to_ascii_lowercase();
                    if !k.is_empty() {
                        st.selected_driver_infs.remove(&k);
                    }
                }
            }
            st.render_drivers();
            st.layout();
        }
        IDC_DRV_BTN_BACKUP_SEL => {
            let scope = st.active_driver_scope();
            if scope == DriverBackupScope::SelectedOnly && st.selected_driver_infs.is_empty() {
                msg_err(
                    st.hwnd,
                    "Driver",
                    "Hãy tích chọn ít nhất 1 gói driver bên thứ ba (oem*.inf).",
                );
                return;
            }
            if st.driver_packages.is_empty() {
                if let Ok(snap) = list_driver_snapshot(&st.logger) {
                    st.drivers = snap.devices;
                    st.driver_packages = snap.store_packages;
                    st.rebuild_driver_rows();
                    st.render_drivers();
                    st.layout();
                }
            }
            let pre_plan = st.current_driver_export_plan(Path::new(""));
            if pre_plan.packages.is_empty() {
                msg_err(
                    st.hwnd,
                    "Driver",
                    "Không có gói phù hợp trong phạm vi đang chọn.",
                );
                return;
            }
            let Some(dir) = pick_folder(st.hwnd, "Chọn thư mục đích lưu bản sao lưu driver")
            else {
                return;
            };
            let plan = st.current_driver_export_plan(Path::new(&dir));
            let scope_label = match scope {
                DriverBackupScope::NetworkOnly => {
                    st.tr("Chỉ driver mạng (LAN/Wi-Fi)", "Network only (LAN/Wi-Fi)")
                }
                DriverBackupScope::ThirdPartyNonNetwork => st.tr(
                    "Driver bên thứ ba ngoài mạng (gồm driver ảo/bổ sung như VB-Audio)",
                    "3rd-party non-network (incl. virtual/add-on such as VB-Audio)",
                ),
                DriverBackupScope::AllThirdParty => st.tr(
                    "Tất cả driver bên thứ ba (Driver Store)",
                    "All 3rd-party (Driver Store)",
                ),
                DriverBackupScope::SelectedOnly => st.tr("Mục đã chọn", "Selected packages"),
            }
            .to_string();

            let mut full_preview_lines = Vec::new();
            for pkg in &plan.packages {
                let grp = match pkg.group {
                    DriverPackageGroup::Network => "Mạng",
                    DriverPackageGroup::NonNetworkThirdParty if pkg.is_virtual_or_addon => {
                        "Ảo/Ngoài mạng"
                    }
                    DriverPackageGroup::NonNetworkThirdParty => "Ngoài mạng",
                    DriverPackageGroup::Unclassified => "Chưa rõ nhóm",
                };
                let att = if pkg.attached_to_device {
                    "Đang gắn"
                } else {
                    "Chưa gắn TB"
                };
                full_preview_lines.push(format!(
                    "- {} ({}) | {} [{} | {}]",
                    pkg.published_inf, pkg.original_inf, pkg.display_name, grp, att
                ));
            }
            let full_preview_txt = format!(
                "DỰ KIẾN XUẤT DRIVER\r\nPhạm vi: {}\r\nThư mục đích: {}\r\nSố gói INF duy nhất sẽ xuất: {}\r\nGói chưa rõ nhóm được giữ riêng (không tự gom): {}\r\nBỏ qua trước khi xuất: {}\r\n\r\nDanh sách gói:\r\n{}",
                scope_label,
                plan.output_dir,
                plan.unique_inf_count,
                plan.unclassified_excluded_count,
                plan.pre_skipped.len(),
                full_preview_lines.join("\r\n")
            );
            set_text(st.drv_detail, &full_preview_txt);

            if plan.packages.is_empty() {
                msg_info(
                    st.hwnd,
                    "Xem trước sao lưu driver",
                    &format!(
                        "Không có gói oem*.inf nào phù hợp để xuất.\r\nPhạm vi: {}\r\nGói chưa rõ nhóm bị giữ riêng: {}\r\nBỏ qua: {}",
                        scope_label,
                        plan.unclassified_excluded_count,
                        plan.pre_skipped.len()
                    ),
                );
                return;
            }

            let max_preview = 14usize;
            let mut shown: Vec<String> = full_preview_lines
                .iter()
                .take(max_preview)
                .cloned()
                .collect();
            if full_preview_lines.len() > max_preview {
                shown.push(format!(
                    "... (+{} gói khác — xem đủ ở ô chi tiết bên dưới)",
                    full_preview_lines.len() - max_preview
                ));
            }
            let confirm_msg = format!(
                "Phạm vi: {}\r\nThư mục đích: {}\r\nSố gói INF duy nhất: {}\r\nGói chưa rõ nhóm không tự xếp vào ngoài mạng: {}\r\n\r\n{}\r\n\r\nBắt đầu sao lưu ngay?",
                scope_label,
                plan.output_dir,
                plan.unique_inf_count,
                plan.unclassified_excluded_count,
                shown.join("\r\n")
            );
            if !msg_confirm(st.hwnd, "Xác nhận danh sách xuất driver", &confirm_msg) {
                return;
            }

            let target_infs: Vec<String> = plan
                .packages
                .iter()
                .map(|p| p.published_inf.clone())
                .collect();
            let pre_skipped_cnt = plan.pre_skipped.len();
            let mode_wire = scope_to_wire_str(scope).to_string();
            st.set_output_dir(dir.clone());
            st.set_status(
                StatusTone::Info,
                &format!("Đang xuất {} gói driver qua PnPUtil...", target_infs.len()),
                Some(20),
                None,
            );
            st.spawn_task(
                move |tx, logger| match export_drivers_with_elevation_if_needed(
                    &target_infs,
                    Path::new(&dir),
                    &mode_wire,
                    &logger,
                ) {
                    Ok(res) => {
                        let item_lines: Vec<String> = res
                            .items
                            .iter()
                            .map(|it| {
                                let st_lbl = match it.status {
                                    DriverExportStatus::Exported => "Thành công",
                                    DriverExportStatus::Skipped => "Bỏ qua",
                                    DriverExportStatus::Failed => "Lỗi",
                                };
                                format!(
                                    "- {} [{}] ({}) : {}",
                                    it.inf_name, st_lbl, it.original_inf_name, it.message
                                )
                            })
                            .collect();
                        let total_skipped = res.skipped_count + pre_skipped_cnt;
                        let summary = format!(
                            "KẾT QUẢ SAO LƯU DRIVER\r\nPhạm vi: {}\r\nThư mục đích: {}\r\nThành công: {} | Bỏ qua: {} | Lỗi: {}\r\nManifest: {}\r\n\r\n{}",
                            scope_label,
                            res.output_dir,
                            res.exported_count,
                            total_skipped,
                            res.failed_count,
                            res.manifest_path,
                            item_lines.join("\r\n")
                        );
                        let _ = tx.send(WorkerEvent::DriverActionDone(
                            summary,
                            Some(res.output_dir),
                        ));
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Error(e, None));
                    }
                },
            );
        }
        IDC_DRV_BTN_RESTORE => {
            if let Some(dir) = pick_folder(st.hwnd, "Chọn thư mục chứa driver (.inf) để cài đặt")
            {
                st.set_status(
                    StatusTone::Info,
                    "Đang cài đặt driver bằng PnPUtil...",
                    Some(20),
                    None,
                );
                st.spawn_task(move |tx, logger| {
                    match restore_drivers_with_elevation(Path::new(&dir), &logger) {
                        Ok(res) => {
                            let msg = format!(
                                "Driver Store: thêm mới {}, sẵn có {}, lỗi {}\r\nThiết bị lỗi: {} -> {}\r\n{}\r\n{}",
                                res.store_added_count,
                                res.store_already_present_count,
                                res.store_failed_count,
                                res.devices_before_problem,
                                res.devices_after_problem,
                                if res.reboot_required {
                                    "Cần khởi động lại máy để hoàn tất."
                                } else {
                                    "Không cần khởi động lại."
                                },
                                res.items
                                    .iter()
                                    .map(|i| format!("- {} [{}]: {}", i.file_name, i.exit_code, i.message))
                                    .collect::<Vec<_>>()
                                    .join("\r\n")
                            );
                            let _ = tx.send(WorkerEvent::DriverActionDone(msg, None));
                            if let Ok(snap) = list_driver_snapshot(&logger) {
                                let _ = tx.send(WorkerEvent::DriversLoaded(snap));
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        IDC_DRV_BTN_USB_REPORT => {
            if let Some(dir) = pick_folder(
                st.hwnd,
                "Chọn thư mục USB lưu thông tin phần cứng (Hardware ID)",
            ) {
                st.set_output_dir(dir.clone());
                let devs = st.drivers.clone();
                st.set_status(
                    StatusTone::Info,
                    "Đang tạo báo cáo Hardware ID ra USB...",
                    Some(35),
                    None,
                );
                st.spawn_task(move |tx, logger| {
                    let list = if devs.is_empty() {
                        list_devices(&logger).unwrap_or_default()
                    } else {
                        devs
                    };
                    match export_network_rescue_report(Path::new(&dir), &list, &logger) {
                        Ok(rep) => {
                            let _ = tx.send(WorkerEvent::DriverActionDone(
                                format!(
                                    "Đã lưu báo cáo ({} thiết bị, {} lỗi):\r\n- {}\r\n- {}",
                                    rep.device_count,
                                    rep.problem_count,
                                    rep.txt_path,
                                    rep.json_path
                                ),
                                Some(dir),
                            ));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        IDC_DRV_BTN_CATALOG => {
            if let Some(idx) = st.focused_driver_idx {
                if let Some(row) = st.driver_rows.get(idx) {
                    if let Some(hw) = row.hardware_ids.first() {
                        let mfg = st
                            .system_info
                            .as_ref()
                            .map(|s| s.manufacturer.as_str())
                            .unwrap_or("");
                        if let Some(hint) = build_lookup_hints(mfg, hw).first() {
                            if let Err(e) = open_official_url(&hint.url) {
                                msg_err(st.hwnd, "Tra cứu driver", &e);
                            }
                            return;
                        }
                    }
                }
            }
            msg_info(
                st.hwnd,
                "Tìm driver trên Microsoft",
                "Hãy bấm vào một thiết bị trong bảng rồi nhấn nút này để mở liên kết Microsoft Update Catalog (cần Internet; nếu đang mất mạng hãy dùng 'Lưu thông tin ra USB').",
            );
        }
        IDC_DRV_BTN_SDIO => {
            if let Some(ref sdio) = st.sdio_exe_path {
                if msg_confirm(
                    st.hwnd,
                    "Mở Snappy Driver Installer Origin (USB)",
                    &format!(
                        "Khởi chạy công cụ cài driver ngoại tuyến có sẵn trên USB:\n{}\n\nChỉ chạy khi bạn chủ động chọn dùng kho driverpack trên USB này.",
                        sdio.display()
                    ),
                ) {
                    match launch_sdio_offline(sdio, &st.logger) {
                        Ok(()) => st.set_status(
                            StatusTone::Info,
                            &format!("Đã mở SDIO ngoại tuyến: {}", sdio.display()),
                            None,
                            None,
                        ),
                        Err(e) => msg_err(st.hwnd, "SDIO ngoại tuyến", &e),
                    }
                }
            } else {
                msg_info(
                    st.hwnd,
                    "SDIO ngoại tuyến",
                    "Không tìm thấy tệp Portable\\SDIO\\SDIO_x64_R891.exe trên ổ USB đang gắn.",
                );
            }
        }

        // Tab 2 Apps
        IDC_APP_EDIT_SEARCH if code == EN_CHANGE => st.render_apps(),
        IDC_APP_COMBO_SRC | IDC_APP_COMBO_STATUS if code == CBN_SELCHANGE => st.render_apps(),
        IDC_APP_BTN_LOAD => {
            st.set_status(
                StatusTone::Info,
                "Đang đọc danh sách ứng dụng đã cài...",
                Some(20),
                None,
            );
            st.spawn_task(
                |tx, logger| match crate::apps::list_installed_apps(&logger) {
                    Ok(apps) => {
                        let _ = tx.send(WorkerEvent::AppsLoaded(apps, None, None));
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Error(e, Some(RetryAction::LoadApps)));
                    }
                },
            );
        }
        IDC_APP_BTN_OPEN_BK => {
            let filter: Vec<u16> = "JSON (*.json)\0*.json\0\0".encode_utf16().collect();
            if let Some(file) = pick_open_file(
                st.hwnd,
                "Mở danh sách ứng dụng (v2 hoặc JSON bản Python cũ)",
                &filter,
            ) {
                st.set_status(
                    StatusTone::Info,
                    "Đang đối chiếu với ứng dụng trên máy...",
                    Some(25),
                    None,
                );
                st.spawn_task(move |tx, logger| {
                    match load_app_backup_and_compare(Path::new(&file), &logger) {
                        Ok(res) => {
                            let _ = tx.send(WorkerEvent::AppsLoaded(
                                res.apps,
                                Some(res.manifest_path),
                                res.notice,
                            ));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        IDC_APP_BTN_SAVE => {
            let selected: Vec<AppEntry> = if st.selected_app_ids.is_empty() {
                st.apps.clone()
            } else {
                st.apps
                    .iter()
                    .filter(|a| st.selected_app_ids.contains(&a.id))
                    .cloned()
                    .collect()
            };
            if selected.is_empty() {
                msg_err(
                    st.hwnd,
                    "Ứng dụng",
                    "Chưa có ứng dụng nào trong danh sách để lưu.",
                );
                return;
            }
            if let Some(file) =
                pick_save_json_file(st.hwnd, "Lưu danh sách ứng dụng", "apps-manifest.json")
            {
                st.spawn_task(move |tx, logger| {
                    match save_apps_manifest_v2(&selected, Path::new(&file), &logger) {
                        Ok(p) => {
                            let _ = tx
                                .send(WorkerEvent::Log(format!("Đã lưu danh sách ứng dụng: {p}")));
                            let _ = tx.send(WorkerEvent::Progress(
                                100,
                                "Đã lưu danh sách ứng dụng".to_string(),
                            ));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        IDC_APP_BTN_SEL_ALL => {
            for &idx in &st.visible_app_indices {
                st.selected_app_ids.insert(st.apps[idx].id.clone());
            }
            st.render_apps();
        }
        IDC_APP_BTN_UNSEL => {
            for &idx in &st.visible_app_indices {
                st.selected_app_ids.remove(&st.apps[idx].id);
            }
            st.render_apps();
        }
        IDC_APP_BTN_SCOOP_SEARCH => {
            let q = get_text(st.app_edit_scoop_q).trim().to_string();
            let label = if q.is_empty() {
                "Đang tải danh sách gói đã kiểm thử từ kho trực tuyến...".to_string()
            } else {
                format!("Đang tìm '{q}' trong kho gói trực tuyến...")
            };
            st.set_status(StatusTone::Info, &label, Some(25), None);
            let retry_q = q.clone();
            st.spawn_task(move |tx, logger| {
                let res = if q.is_empty() {
                    load_curated_tested_scoop_catalog(&logger)
                } else {
                    search_scoop_catalog(&q, &logger)
                };
                match res {
                    Ok(list) => {
                        let _ = tx.send(WorkerEvent::ScoopSearched(list));
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Error(
                            e,
                            Some(RetryAction::SearchScoop(retry_q)),
                        ));
                    }
                }
            });
        }
        IDC_APP_COMBO_SCOOP_PICK if code == CBN_SELCHANGE => {
            let sel = combo_cur_sel(st.app_combo_scoop_pick);
            if sel >= 0 {
                if let Some(pkg) = st.scoop_results.get(sel as usize) {
                    let detail = st.format_scoop_entry_detail(pkg);
                    set_text(st.app_detail, &detail);
                }
            }
        }
        IDC_APP_BTN_SCOOP_DL => {
            let sel = combo_cur_sel(st.app_combo_scoop_pick).max(0) as usize;
            let Some(pkg) = st.scoop_results.get(sel).cloned() else {
                msg_err(
                    st.hwnd,
                    "Kho gói",
                    "Hãy bấm 'Tìm kho gói' trước để chọn ứng dụng muốn tải về USB.",
                );
                return;
            };
            if pkg.manual_only || !pkg.tested_supported {
                msg_info(
                    st.hwnd,
                    "Gói cần Cài thủ công",
                    &format!(
                        "Gói '{}' ({}) ở chế độ Cài thủ công.\r\nLý do: {}\r\nURL chính thức: {}\r\nSHA-256: {}",
                        pkg.name,
                        pkg.architecture,
                        pkg.support_reason,
                        pkg.url.as_deref().unwrap_or(&pkg.homepage),
                        pkg.hash.as_deref().unwrap_or("—")
                    ),
                );
                return;
            }
            if let Some(dir) = pick_folder(st.hwnd, "Chọn thư mục trên USB hoặc ổ đĩa lưu bộ cài")
            {
                set_text(st.app_lbl_dl_dir, &format!("Thư mục bộ cài: {dir}"));
                if !msg_confirm(
                    st.hwnd,
                    "Xác nhận tải bộ cài về USB",
                    &format!(
                        "Sẽ tải [{}] {} v{} ({})\r\nSHA-256: {}\r\nLưu tại: {}",
                        pkg.bucket,
                        pkg.name,
                        pkg.version,
                        pkg.architecture,
                        pkg.hash.as_deref().unwrap_or("—"),
                        dir
                    ),
                ) {
                    return;
                }
                let mpath = st.apps_manifest_path.clone();
                st.set_status(
                    StatusTone::Info,
                    &format!("Đang tải {} về USB...", pkg.name),
                    Some(20),
                    None,
                );
                st.spawn_task(move |tx, logger| {
                    match download_scoop_package(
                        &pkg,
                        Path::new(&dir),
                        mpath.as_deref().map(Path::new),
                        &logger,
                    ) {
                        Ok(dl) => {
                            let msg = format!(
                                "Đã tải {}: {}\r\nĐường dẫn tương đối: {}\r\nSHA-256: {}",
                                dl.app_name,
                                dl.absolute_path.as_deref().unwrap_or("—"),
                                dl.relative_path.as_deref().unwrap_or("—"),
                                dl.sha256.as_deref().unwrap_or("—")
                            );
                            let manifest_out = mpath.or_else(|| {
                                Some(
                                    Path::new(&dir)
                                        .join("apps-manifest.json")
                                        .to_string_lossy()
                                        .to_string(),
                                )
                            });
                            let _ = tx.send(WorkerEvent::ScoopDownloaded(msg, dir, manifest_out));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        IDC_APP_BTN_PICK_INST_DIR => {
            if let Some(dir) = pick_folder(
                st.hwnd,
                "Chọn thư mục cài đặt ứng dụng (tách riêng nơi chứa bộ cài)",
            ) {
                set_text(st.app_edit_inst_dir, &dir);
            }
        }
        IDC_APP_BTN_RESTORE => {
            if st.is_winpe_view() {
                msg_err(
                    st.hwnd,
                    "WinPE",
                    "Trong WinPE không cài đặt ứng dụng trực tiếp; hãy khởi động vào Windows rồi cài lại.",
                );
                return;
            }
            let selected: Vec<AppEntry> = st
                .apps
                .iter()
                .filter(|a| st.selected_app_ids.contains(&a.id))
                .cloned()
                .collect();
            if selected.is_empty() {
                msg_err(
                    st.hwnd,
                    "Ứng dụng",
                    "Hãy tích chọn ít nhất 1 ứng dụng cần cài đặt.",
                );
                return;
            }
            let mdir = st
                .apps_manifest_path
                .as_deref()
                .and_then(|p| Path::new(p).parent());
            let checks = verify_offline_installers(&selected, mdir);
            if !checks.is_empty() {
                let mut preview_msg =
                    String::from("Kiểm tra toàn vẹn SHA-256 bộ cài đã lưu trước khi chạy:\r\n");
                for c in &checks {
                    let tag = match c.integrity_state {
                        IntegrityState::Verified => "SHA-256 khớp",
                        IntegrityState::NoReferenceHash => "Chưa có hash tham chiếu",
                        IntegrityState::Mismatch => "KHÔNG HỢP LỆ / BỊ CHẶN",
                        IntegrityState::MissingFile => "Thiếu tệp bộ cài",
                    };
                    preview_msg.push_str(&format!(
                        "- {} ({}) -> [{}]\r\n",
                        c.app_name, c.file_path, tag
                    ));
                }
                preview_msg.push_str("\r\nBạn xác nhận chạy các bộ cài hợp lệ này chứ?");
                if !msg_confirm(st.hwnd, "Xác nhận cài từ bộ cài đã lưu", &preview_msg)
                {
                    return;
                }
            }
            let custom_dir_raw = get_text(st.app_edit_inst_dir).trim().to_string();
            let custom_dir_opt = if custom_dir_raw.is_empty() || custom_dir_raw.starts_with('(') {
                None
            } else {
                Some(custom_dir_raw)
            };
            let requests: Vec<AppInstallRequestItem> = selected
                .into_iter()
                .map(|app| AppInstallRequestItem {
                    install_dir: if app.supports_custom_install_dir {
                        custom_dir_opt.clone()
                    } else {
                        None
                    },
                    app,
                })
                .collect();
            let mpath = st.apps_manifest_path.clone();
            st.set_status(
                StatusTone::Info,
                "Đang cài đặt các ứng dụng đã chọn...",
                Some(15),
                None,
            );
            st.spawn_task(move |tx, logger| {
                match restore_apps(
                    requests,
                    true,
                    !checks.is_empty(),
                    mpath.as_deref().map(Path::new),
                    &logger,
                ) {
                    Ok(sum) => {
                        let mut msg = format!(
                            "Kết quả: thành công {}, lỗi {}, bỏ qua {}\r\n",
                            sum.installed_count, sum.failed_count, sum.skipped_count
                        );
                        for it in &sum.items {
                            msg.push_str(&format!(
                                "- {} [{}]: {}\r\n",
                                it.app_name, it.method, it.message
                            ));
                        }
                        if !sum.cli_checks.is_empty() {
                            msg.push_str("\r\nKiểm tra lệnh CLI trong PATH:\r\n");
                            for c in &sum.cli_checks {
                                msg.push_str(&format!(
                                    "- {} ({}): {:?} | PATH: {} | Vị trí đúng: {}\r\n",
                                    c.app_name,
                                    c.command,
                                    c.status,
                                    c.resolved_path.as_deref().unwrap_or("Không có"),
                                    c.verified_bin_dir.as_deref().unwrap_or("—")
                                ));
                            }
                        }
                        let _ = tx.send(WorkerEvent::AppsRestored(
                            sum.rescanned_apps,
                            sum.cli_checks,
                            msg,
                        ));
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Error(e, None));
                    }
                }
            });
        }
        IDC_APP_BTN_CHECK_CLI => {
            let target: Vec<AppEntry> = if st.selected_app_ids.is_empty() {
                st.apps.clone()
            } else {
                st.apps
                    .iter()
                    .filter(|a| st.selected_app_ids.contains(&a.id))
                    .cloned()
                    .collect()
            };
            st.spawn_task(move |tx, _| {
                let mut all = Vec::new();
                for app in &target {
                    all.extend(verify_cli_commands_for_app(app, None));
                }
                let msg = if all.is_empty() {
                    "Không thấy lệnh CLI nào thiếu hoặc trỏ sai PATH.".to_string()
                } else {
                    all.iter()
                        .map(|c| {
                            format!(
                                "- {} ({}): {:?} | PATH: {} | Bin: {}",
                                c.app_name,
                                c.command,
                                c.status,
                                c.resolved_path.as_deref().unwrap_or("Chưa có trong PATH"),
                                c.verified_bin_dir.as_deref().unwrap_or("—")
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\r\n")
                };
                let _ = tx.send(WorkerEvent::CliChecked(all, msg));
            });
        }
        IDC_APP_BTN_FIX_CLI => {
            let needs: Vec<CliPathCheckItem> = st
                .last_cli_checks
                .iter()
                .filter(|c| c.needs_user_path_update && c.verified_bin_dir.is_some())
                .cloned()
                .collect();
            if needs.is_empty() {
                msg_info(
                    st.hwnd,
                    "Cập nhật PATH",
                    "Không có lệnh CLI nào bị thiếu hoặc trỏ nhầm cần cập nhật PATH người dùng.",
                );
                return;
            }
            st.spawn_task(move |tx, logger| {
                let mut lines = Vec::new();
                let mut updated_all = Vec::new();
                for c in needs {
                    let bin = c.verified_bin_dir.clone().unwrap_or_default();
                    match add_cli_dir_to_user_path_and_reverify(
                        &c.app_id,
                        &c.app_name,
                        &c.command,
                        &bin,
                        &logger,
                    ) {
                        Ok(u) => {
                            lines.push(format!(
                                "Môi trường mới -> {}: {:?} ({})",
                                u.command,
                                u.status,
                                u.resolved_path.as_deref().unwrap_or("—")
                            ));
                            updated_all.push(u);
                        }
                        Err(e) => lines.push(format!("Lỗi {}: {e}", c.command)),
                    }
                }
                let _ = tx.send(WorkerEvent::CliChecked(updated_all, lines.join("\r\n")));
            });
        }

        // Tab 3 App Data
        IDC_AD_BTN_SCAN_LIVE => {
            let profile = std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default"));
            let uname = st
                .system_info
                .as_ref()
                .map(|s| s.username.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_default();
            let part = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
            st.spawn_task(move |tx, _| {
                let cands = scan_app_data_presets(&profile);
                let info = format!(
                    "Đã quét cấu hình từ {}. Không bao gồm Chrome, Edge và phiên đăng nhập.",
                    profile.display()
                );
                let _ = tx.send(WorkerEvent::AppDataCandidatesLoaded(
                    cands, uname, part, info,
                ));
            });
        }
        IDC_AD_BTN_SCAN_WINPE => {
            let Some(part) = selected_partition_root(st) else {
                msg_err(
                    st.hwnd,
                    "Dữ liệu app",
                    "Hãy chuyển sang chế độ WinPE và chọn bản Windows + hồ sơ người dùng trước.",
                );
                return;
            };
            let Some((uname, profile_dir)) = selected_target_profile(st) else {
                msg_err(
                    st.hwnd,
                    "Dữ liệu app",
                    "Ổ Windows đang chọn chưa có hồ sơ người dùng hợp lệ.",
                );
                return;
            };
            st.spawn_task(move |tx, _| {
                let cands = scan_app_data_presets(Path::new(&profile_dir));
                let info =
                    format!("Đã quét cấu hình từ Windows {part} | Hồ sơ '{uname}': {profile_dir}");
                let _ = tx.send(WorkerEvent::AppDataCandidatesLoaded(
                    cands, uname, part, info,
                ));
            });
        }
        IDC_AD_BTN_ADD_FILE => {
            let filter: Vec<u16> = "Tệp / Tài liệu (*.json;*.zip;*.md;*.html;*.txt;*.*)\0*.*\0\0"
                .encode_utf16()
                .collect();
            if let Some(file) = pick_open_file(
                st.hwnd,
                "Chọn tệp cấu hình, bản xuất ChatGPT/Claude hoặc artifact",
                &filter,
            ) {
                if is_blocked_app_data_path(Path::new(&file)) {
                    msg_err(
                        st.hwnd,
                        "Bị chặn theo chính sách",
                        "Không chọn dữ liệu của Chrome, Edge hoặc phiên đăng nhập.",
                    );
                    return;
                }
                let base = selected_target_profile(st)
                    .map(|(_, p)| PathBuf::from(p))
                    .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from));
                match make_custom_candidate(
                    Path::new(&file),
                    base.as_deref(),
                    AppDataCategory::ReferenceDoc,
                ) {
                    Ok(cand) => {
                        st.ad_mode_restore = false;
                        st.ad_checked_candidates.insert(cand.id.clone());
                        st.ad_candidates.push(cand);
                        st.render_app_data();
                    }
                    Err(e) => msg_err(st.hwnd, "Dữ liệu app", &e),
                }
            }
        }
        IDC_AD_BTN_ADD_FOLDER => {
            if let Some(dir) = pick_folder(
                st.hwnd,
                "Chọn thư mục cấu hình hoặc tài liệu để thêm vào bản sao lưu",
            ) {
                if is_blocked_app_data_path(Path::new(&dir)) {
                    msg_err(
                        st.hwnd,
                        "Bị chặn theo chính sách",
                        "Không chọn thư mục thuộc Chrome, Edge hoặc vùng phiên đăng nhập.",
                    );
                    return;
                }
                let base = selected_target_profile(st)
                    .map(|(_, p)| PathBuf::from(p))
                    .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from));
                match make_custom_candidate(
                    Path::new(&dir),
                    base.as_deref(),
                    AppDataCategory::AppConfig,
                ) {
                    Ok(cand) => {
                        st.ad_mode_restore = false;
                        st.ad_checked_candidates.insert(cand.id.clone());
                        st.ad_candidates.push(cand);
                        st.render_app_data();
                    }
                    Err(e) => msg_err(st.hwnd, "Dữ liệu app", &e),
                }
            }
        }
        IDC_AD_BTN_SEL_ALL => {
            if st.ad_mode_restore {
                for p in &st.ad_restore_items {
                    if p.backup_exists {
                        st.ad_checked_restore.insert(p.item.id.clone());
                    }
                }
            } else {
                for c in &st.ad_candidates {
                    if c.exists {
                        st.ad_checked_candidates.insert(c.id.clone());
                    }
                }
            }
            st.render_app_data();
        }
        IDC_AD_BTN_UNSEL => {
            if st.ad_mode_restore {
                st.ad_checked_restore.clear();
            } else {
                st.ad_checked_candidates.clear();
            }
            st.render_app_data();
        }
        IDC_AD_BTN_BACKUP => {
            let chosen: Vec<AppDataSourceCandidate> = st
                .ad_candidates
                .iter()
                .filter(|c| c.exists && st.ad_checked_candidates.contains(&c.id))
                .cloned()
                .collect();
            if chosen.is_empty() {
                msg_err(
                    st.hwnd,
                    "Dữ liệu app",
                    "Hãy tích chọn ít nhất 1 mục đang có sẵn để sao lưu.",
                );
                return;
            }
            if let Some(dir) = pick_folder(st.hwnd, "Chọn thư mục USB / ổ đĩa lưu Dữ liệu app")
            {
                let probe = probe_directory_writable(Path::new(&dir));
                if !probe.writable {
                    msg_err(st.hwnd, "Thư mục đích bị khóa ghi", &probe.guidance);
                    return;
                }
                if !ensure_zalo_ready_or_abort(st.hwnd, &chosen) {
                    return;
                }
                let uname = if st.ad_source_username.is_empty() {
                    selected_target_profile(st)
                        .map(|(u, _)| u)
                        .unwrap_or_else(|| "User".to_string())
                } else {
                    st.ad_source_username.clone()
                };
                let part = if st.ad_source_partition.is_empty() {
                    selected_partition_root(st).unwrap_or_else(|| "C:".to_string())
                } else {
                    st.ad_source_partition.clone()
                };
                st.set_output_dir(dir.clone());
                st.set_status(
                    StatusTone::Info,
                    "Đang sao lưu Dữ liệu ứng dụng ra USB...",
                    Some(25),
                    None,
                );
                st.spawn_task(move |tx, logger| {
                    match backup_app_data(&chosen, Path::new(&dir), &uname, &part, &logger) {
                        Ok(res) => {
                            let header = if res.partial_success {
                                format!(
                                    "Sao lưu hoàn tất một phần: {} mục thành công ({} mục lỗi), {} tệp ({})",
                                    res.copied_items,
                                    res.failed_count,
                                    res.total_files,
                                    format_human_bytes(res.total_bytes)
                                )
                            } else {
                                format!(
                                    "Đã sao lưu {} mục ({} tệp, {})",
                                    res.copied_items,
                                    res.total_files,
                                    format_human_bytes(res.total_bytes)
                                )
                            };
                            let mut fail_notes = Vec::new();
                            for f in &res.failed_items {
                                fail_notes.push(format!("[LỖI] {}: {}", f.name, f.reason));
                            }
                            let msg = format!(
                                "{header}\r\nManifest: {}\r\n{}\r\n{}",
                                res.manifest_path,
                                fail_notes.join("\r\n"),
                                res.skipped_messages.join("\r\n")
                            );
                            let _ = tx.send(WorkerEvent::AppDataBackupDone(
                                msg,
                                Some(res.output_dir),
                                res.partial_success,
                            ));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        IDC_AD_BTN_ADD_ZALO => {
            let profile = selected_target_profile(st)
                .map(|(_, p)| PathBuf::from(p))
                .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
                .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default"));
            let picked_dir: Option<PathBuf> = if let Some(detected) =
                default_zalo_user_data_dir(&profile)
            {
                let t = to_wide_null("Thêm dữ liệu người dùng Zalo");
                let m = to_wide_null(&format!(
                        "Tìm thấy dữ liệu Zalo tại:\n{}\n\n- YES: Dùng thư mục này (sẽ ước tính dung lượng; chặn bộ cài %LocalAppData%\\Programs\\Zalo).\n- NO: Tự chọn thư mục lưu Zalo khác.\n- CANCEL: Bỏ qua.",
                        detected.display()
                    ));
                let ans = MessageBoxW(
                    st.hwnd,
                    m.as_ptr(),
                    t.as_ptr(),
                    MB_YESNOCANCEL | MB_ICONINFORMATION,
                );
                if ans == IDYES {
                    Some(detected)
                } else if ans == IDNO {
                    pick_folder(
                        st.hwnd,
                        "Chọn thư mục dữ liệu người dùng Zalo (VD: ZaloData)",
                    )
                    .map(PathBuf::from)
                } else {
                    None
                }
            } else {
                pick_folder(
                    st.hwnd,
                    "Không tự thấy %AppData%\\ZaloData — Chọn thư mục dữ liệu Zalo tùy chỉnh",
                )
                .map(PathBuf::from)
            };
            if let Some(dir) = picked_dir {
                match make_zalo_data_candidate(&dir, Some(&profile)) {
                    Ok(cand) => {
                        let preview_sz = format_human_bytes(cand.size_bytes.unwrap_or(0));
                        let preview_files = cand.file_count.unwrap_or(0);
                        st.ad_mode_restore = false;
                        if let Some(existing) = st
                            .ad_candidates
                            .iter_mut()
                            .find(|c| c.source_path.eq_ignore_ascii_case(&cand.source_path))
                        {
                            *existing = cand.clone();
                        } else {
                            st.ad_candidates.push(cand.clone());
                        }
                        st.ad_checked_candidates.insert(cand.id.clone());
                        st.render_app_data();
                        st.set_status(
                            StatusTone::Ready,
                            &format!("Đã thêm {}: {preview_sz} ({preview_files} tệp).", cand.name),
                            None,
                            None,
                        );
                    }
                    Err(e) => msg_err(st.hwnd, "Dữ liệu Zalo", &e),
                }
            }
        }
        IDC_AD_BTN_VAULT => {
            if let Some(sel) = prompt_vault_setup_dialog(
                st.hwnd,
                &st.selected_wifi_profiles,
                &st.selected_ssh_files,
                st.sample_wifi_profiles.as_deref(),
                st.sample_ssh_files.as_deref(),
            ) {
                st.selected_wifi_profiles = sel.wifi_profiles.clone();
                st.selected_ssh_files = sel.ssh_files.clone();
                st.vault_password = Some(Zeroizing::new(sel.password.to_string()));
                st.chk_vault = true;
                set_checked(st.ov_chk_vault, true);
                EnableWindow(st.ov_btn_cfg_vault, 1);
                st.refresh_overview_dynamic_text();

                let confirm_txt = format!(
                    "Đã lưu lựa chọn: {} hồ sơ Wi-Fi và {} tệp SSH.\n\nBạn có muốn xác nhận tạo tệp gói mã hóa (.frvault) ra USB ngay lúc này không?\n(Chọn No nếu bạn chỉ muốn đính kèm khi bấm Sao lưu toàn bộ ở tab Tổng quan.)",
                    st.selected_wifi_profiles.len(),
                    st.selected_ssh_files.len()
                );
                if msg_confirm(st.hwnd, "Xác nhận tạo gói mã hóa (.frvault)", &confirm_txt)
                {
                    if let Some(out_dir) = pick_folder(
                        st.hwnd,
                        "Chọn thư mục trên USB để lưu fastrestore-secrets.frvault",
                    ) {
                        let probe = probe_directory_writable(Path::new(&out_dir));
                        if !probe.writable {
                            msg_err(st.hwnd, "Thư mục đích bị khóa ghi", &probe.guidance);
                            return;
                        }
                        let out_file = Path::new(&out_dir).join(VAULT_DEFAULT_FILE_NAME);
                        let wifi = sel.wifi_profiles;
                        let ssh = sel.ssh_files;
                        let pw = sel.password;
                        st.set_output_dir(out_dir);
                        st.set_status(
                            StatusTone::Info,
                            "Đang mã hóa Wi-Fi & SSH (Argon2id + AES-256-GCM)...",
                            Some(35),
                            None,
                        );
                        st.spawn_task(move |tx, logger| {
                            match create_encrypted_vault_package(
                                &wifi,
                                &ssh,
                                &out_file,
                                &pw,
                                None,
                                None,
                                &logger,
                            ) {
                                Ok(res) => {
                                    let partial = !res.warnings.is_empty();
                                    let warn_txt = if res.warnings.is_empty() {
                                        String::new()
                                    } else {
                                        format!("\r\nCảnh báo:\r\n{}", res.warnings.join("\r\n"))
                                    };
                                    let msg = format!(
                                        "Đã tạo gói mã hóa Wi-Fi & SSH: {} Wi-Fi, {} SSH\r\nTệp: {}{warn_txt}",
                                        res.wifi_count, res.ssh_count, res.vault_path
                                    );
                                    let _ = tx.send(WorkerEvent::AppDataBackupDone(
                                        msg,
                                        Some(
                                            Path::new(&res.vault_path)
                                                .parent()
                                                .unwrap_or_else(|| Path::new("."))
                                                .to_string_lossy()
                                                .to_string(),
                                        ),
                                        partial,
                                    ));
                                }
                                Err(e) => {
                                    let _ = tx.send(WorkerEvent::Error(e, None));
                                }
                            }
                        });
                    }
                }
            }
        }
        IDC_AD_BTN_OPEN_MANIFEST => {
            let filter: Vec<u16> = "JSON (*.json)\0*.json\0\0".encode_utf16().collect();
            if let Some(file) = pick_open_file(st.hwnd, "Mở tệp app-data-manifest.json", &filter)
            {
                let profile = std::env::var_os("USERPROFILE")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default"));
                st.spawn_task(move |tx, _| {
                    match load_app_data_manifest(Path::new(&file), &profile) {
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
        IDC_AD_BTN_RESTORE => {
            if st.is_winpe_view() {
                msg_err(
                    st.hwnd,
                    "WinPE",
                    "Khôi phục Dữ liệu app về máy thực hiện sau khi khởi động lại vào Windows.",
                );
                return;
            }
            if !st.ad_mode_restore {
                msg_err(
                    st.hwnd,
                    "Dữ liệu app",
                    "Hãy bấm 'Mở backup dữ liệu app' trước để xem trước vị trí khôi phục.",
                );
                return;
            }
            let chosen: Vec<AppDataRestorePreviewItem> = st
                .ad_restore_items
                .iter()
                .filter(|p| p.backup_exists && st.ad_checked_restore.contains(&p.item.id))
                .cloned()
                .collect();
            if chosen.is_empty() {
                msg_err(
                    st.hwnd,
                    "Dữ liệu app",
                    "Hãy tích chọn ít nhất 1 mục hợp lệ để khôi phục.",
                );
                return;
            }
            if !msg_confirm(
                st.hwnd,
                "Xác nhận khôi phục Dữ liệu app",
                &format!(
                    "Sẽ chép an toàn {} mục qua thư mục tạm rồi thay thế vào hồ sơ người dùng hiện tại. Nếu đích đã có dữ liệu, bản cũ được đổi tên thành .bak và tự hoàn tác nếu có lỗi. Tiếp tục?",
                    chosen.len()
                ),
            ) {
                return;
            }
            st.set_status(
                StatusTone::Info,
                "Đang khôi phục Dữ liệu ứng dụng an toàn...",
                Some(25),
                None,
            );
            st.spawn_task(
                move |tx, logger| match restore_app_data_items(&chosen, &logger) {
                    Ok(res) => {
                        let msg = format!(
                            "Kết quả: thành công {}, lỗi {}, đã lưu .bak {}\r\n{}",
                            res.restored_count,
                            res.failed_count,
                            res.backup_created_count,
                            res.messages.join("\r\n")
                        );
                        let _ = tx.send(WorkerEvent::AppDataRestored(msg));
                    }
                    Err(e) => {
                        let _ = tx.send(WorkerEvent::Error(e, None));
                    }
                },
            );
        }

        // Tab 4 PATH
        IDC_PATH_COMBO_SCOPE if code == CBN_SELCHANGE => {
            st.path_scope = if combo_cur_sel(st.path_combo_scope) == 1 {
                PathScope::System
            } else {
                PathScope::User
            };
            if let Some(bk) = st.loaded_path_backup.clone() {
                if let Ok(prev) = preview_path_restore(st.path_scope.clone(), &bk) {
                    st.path_edited_entries =
                        prev.items.iter().map(|i| i.raw_entry.clone()).collect();
                    st.path_checked = prev.items.iter().map(|i| i.selected_by_default).collect();
                    st.path_preview = Some(prev);
                }
            }
            st.render_path_preview();
        }
        IDC_PATH_BTN_LOAD => {
            st.spawn_task(move |tx, _| match capture_path_snapshot() {
                Ok(snap) => {
                    let _ = tx.send(WorkerEvent::LivePathLoaded(snap));
                }
                Err(e) => {
                    let _ = tx.send(WorkerEvent::Error(e, None));
                }
            });
        }
        IDC_PATH_BTN_BACKUP => {
            if let Some(file) =
                pick_save_json_file(st.hwnd, "Lưu bản sao lưu PATH", "path-backup.json")
            {
                st.spawn_task(move |tx, logger| {
                    match save_path_backup(Path::new(&file), &logger) {
                        Ok(snap) => {
                            let _ = tx.send(WorkerEvent::LivePathLoaded(snap));
                            let _ = tx.send(WorkerEvent::Log(format!("Đã lưu PATH ra {file}")));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        IDC_PATH_BTN_OPEN_BK => {
            let filter: Vec<u16> = "JSON (*.json)\0*.json\0\0".encode_utf16().collect();
            if let Some(file) = pick_open_file(st.hwnd, "Mở tệp path-backup.json", &filter) {
                let scope = st.path_scope.clone();
                st.spawn_task(move |tx, _| match load_path_backup(Path::new(&file)) {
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
        IDC_PATH_BTN_APPLY_EDIT => {
            if let Some(row) = lv_selected_row(st.path_list) {
                let val = get_text(st.path_edit_sel).trim().to_string();
                if let Some(slot) = st.path_edited_entries.get_mut(row as usize) {
                    *slot = val;
                    st.render_path_preview();
                }
            }
        }
        IDC_PATH_BTN_SUGGEST => {
            if let Some(row) = lv_selected_row(st.path_list) {
                if let Some(prev) = &st.path_preview {
                    if let Some(item) = prev.items.get(row as usize) {
                        if let Some(sug) = &item.suggested_entry {
                            set_text(st.path_edit_sel, sug);
                            if let Some(slot) = st.path_edited_entries.get_mut(row as usize) {
                                *slot = sug.clone();
                                st.render_path_preview();
                            }
                        }
                    }
                }
            }
        }
        IDC_PATH_BTN_MERGE => {
            if st.is_winpe_view() {
                msg_err(
                    st.hwnd,
                    "WinPE",
                    "Không ghi PATH từ trong WinPE; hãy thực hiện sau khi khởi động lại Windows.",
                );
                return;
            }
            let mut chosen = Vec::new();
            for (idx, val) in st.path_edited_entries.iter().enumerate() {
                if st.path_checked.get(idx).copied().unwrap_or(false) && !val.trim().is_empty() {
                    chosen.push(val.trim().to_string());
                }
            }
            if chosen.is_empty() {
                msg_err(
                    st.hwnd,
                    "PATH",
                    "Hãy tích chọn ít nhất 1 đường dẫn PATH muốn thêm.",
                );
                return;
            }
            let preferred_reg_type = st.loaded_path_backup.as_ref().map(|b| {
                if st.path_scope == PathScope::User {
                    b.user_path.reg_type.clone()
                } else {
                    b.system_path.reg_type.clone()
                }
            });
            if st.path_scope == PathScope::System {
                if !is_checked(st.path_chk_sys) {
                    msg_err(
                        st.hwnd,
                        "PATH hệ thống",
                        "Hãy tích vào ô xác nhận ghi vào System PATH trước.",
                    );
                    return;
                }
                if !msg_confirm(
                    st.hwnd,
                    "Xác nhận ghi System PATH",
                    "Thao tác ảnh hưởng toàn bộ tài khoản và có lưu điểm hoàn tác. Tiếp tục?",
                ) {
                    return;
                }
                st.spawn_task(move |tx, logger| {
                    match apply_system_path_merge_with_elevation(
                        &chosen,
                        true,
                        preferred_reg_type.as_deref(),
                        &logger,
                    ) {
                        Ok(res) => {
                            let _ = tx.send(WorkerEvent::PathApplied(
                                format!(
                                    "Đã cập nhật System PATH (+{} mục, kiểu {}). Điểm hoàn tác: {}",
                                    res.added_count, res.reg_type, res.undo_snapshot_path
                                ),
                                None,
                            ));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            } else {
                st.spawn_task(move |tx, logger| {
                    match apply_user_path_merge(&chosen, preferred_reg_type.as_deref(), &logger) {
                        Ok(res) => {
                            let undo = res.undo_snapshot_path.clone();
                            let _ = tx.send(WorkerEvent::PathApplied(
                                format!(
                                    "Đã cập nhật User PATH (+{} mục, kiểu {}). Điểm hoàn tác: {}",
                                    res.added_count, res.reg_type, res.undo_snapshot_path
                                ),
                                Some(undo),
                            ));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        IDC_PATH_BTN_UNDO => {
            if let Some(undo_path) = st.last_undo_path.clone() {
                st.spawn_task(move |tx, logger| {
                    match undo_user_path_from_snapshot(Path::new(&undo_path), &logger) {
                        Ok(res) => {
                            let _ = tx.send(WorkerEvent::PathApplied(
                                format!(
                                    "Đã hoàn tác User PATH về trạng thái trước ({} mục).",
                                    res.final_entries.len()
                                ),
                                None,
                            ));
                        }
                        Err(e) => {
                            let _ = tx.send(WorkerEvent::Error(e, None));
                        }
                    }
                });
            }
        }
        _ => {}
    }
}

pub unsafe fn on_notify(st: &mut AppUiState, lparam: LPARAM) {
    let nm = &*(lparam as *const NMHDR);
    if nm.idFrom == IDC_TAB_MAIN as usize && nm.code == TCN_SELCHANGE {
        let sel = SendMessageW(st.tab_ctrl, TCM_GETCURSEL, 0, 0) as usize;
        st.active_tab = sel.min(4);
        st.show_active_tab();
        st.layout();
        return;
    }
    if st.is_populating {
        return;
    }
    if nm.code == LVN_ITEMCHANGED {
        let nmlv = &*(lparam as *const NMLISTVIEW);
        let row = nmlv.iItem;
        if row < 0 {
            return;
        }
        let state_changed = (nmlv.uChanged & LVIF_STATE) != 0;
        let check_toggled = ((nmlv.uNewState ^ nmlv.uOldState) & LVIS_STATEIMAGEMASK) != 0;
        let row_selected = (nmlv.uNewState & LVIS_SELECTED) != 0;

        if nm.idFrom == IDC_OV_OP_LIST as usize && check_toggled && state_changed {
            if (row as usize) < 6 {
                st.opened_restore_picks[row as usize] = (nmlv.uNewState >> 12) == 2;
            }
        } else if nm.idFrom == IDC_DRV_LIST as usize {
            if check_toggled && state_changed {
                if let Some(&row_idx) = st.visible_driver_indices.get(row as usize) {
                    if let Some(drv_row) = st.driver_rows.get(row_idx) {
                        let inf_key = drv_row.published_inf.to_ascii_lowercase();
                        let can_pick = drv_row.is_third_party && !inf_key.is_empty();
                        let now_checked = (nmlv.uNewState >> 12) == 2;
                        if can_pick {
                            if now_checked {
                                st.selected_driver_infs.insert(inf_key.clone());
                            } else {
                                st.selected_driver_infs.remove(&inf_key);
                            }
                            st.is_populating = true;
                            for (vis_r, &idx2) in st.visible_driver_indices.iter().enumerate() {
                                if vis_r as i32 != row {
                                    if let Some(other) = st.driver_rows.get(idx2) {
                                        if other.published_inf.eq_ignore_ascii_case(&inf_key) {
                                            lv_set_checked(st.drv_list, vis_r as i32, now_checked);
                                        }
                                    }
                                }
                            }
                            st.is_populating = false;
                            st.update_driver_selection_label();
                            if st.active_driver_scope() == DriverBackupScope::SelectedOnly {
                                PostMessageW(st.hwnd, WM_APP_REFRESH_DRIVERS, 0, 0);
                            } else {
                                st.layout();
                            }
                        } else if now_checked {
                            st.is_populating = true;
                            lv_set_checked(st.drv_list, row, false);
                            st.is_populating = false;
                        }
                    }
                }
            }
            if row_selected {
                if let Some(&row_idx) = st.visible_driver_indices.get(row as usize) {
                    st.focused_driver_idx = Some(row_idx);
                    if let Some(drv_row) = st.driver_rows.get(row_idx).cloned() {
                        st.update_driver_detail(&drv_row);
                    }
                }
            }
        } else if nm.idFrom == IDC_APP_LIST as usize && check_toggled && state_changed {
            if let Some(&app_idx) = st.visible_app_indices.get(row as usize) {
                let app_id = st.apps[app_idx].id.clone();
                if (nmlv.uNewState >> 12) == 2 {
                    st.selected_app_ids.insert(app_id);
                } else {
                    st.selected_app_ids.remove(&app_id);
                }
                st.update_install_dir_gate();
            }
        } else if nm.idFrom == IDC_AD_LIST as usize {
            if check_toggled && state_changed {
                let checked = (nmlv.uNewState >> 12) == 2;
                if st.ad_mode_restore {
                    if let Some(prev) = st.ad_restore_items.get(row as usize) {
                        if prev.backup_exists {
                            if checked {
                                st.ad_checked_restore.insert(prev.item.id.clone());
                            } else {
                                st.ad_checked_restore.remove(&prev.item.id);
                            }
                        } else if checked {
                            st.is_populating = true;
                            lv_set_checked(st.ad_list, row, false);
                            st.is_populating = false;
                        }
                    }
                } else if let Some(cand) = st.ad_candidates.get(row as usize) {
                    if cand.exists {
                        if checked {
                            st.ad_checked_candidates.insert(cand.id.clone());
                        } else {
                            st.ad_checked_candidates.remove(&cand.id);
                        }
                    } else if checked {
                        st.is_populating = true;
                        lv_set_checked(st.ad_list, row, false);
                        st.is_populating = false;
                    }
                }
            }
            if row_selected {
                if st.ad_mode_restore {
                    if let Some(prev) = st.ad_restore_items.get(row as usize) {
                        set_text(
                            st.ad_detail,
                            &format!(
                                "Mục: {}\r\nTrong backup: {}\r\nĐích trên máy: {}\r\n{} tệp ({} bytes)",
                                prev.item.name,
                                prev.backup_abs_path,
                                prev.target_dest_path,
                                prev.item.file_count,
                                prev.item.size_bytes
                            ),
                        );
                    }
                } else if let Some(cand) = st.ad_candidates.get(row as usize) {
                    let size_line = match (cand.size_bytes, cand.file_count) {
                        (Some(b), Some(f)) => {
                            format!("{} ({f} tệp)", format_human_bytes(b))
                        }
                        (Some(b), None) => format_human_bytes(b),
                        _ => "Chưa ước tính".to_string(),
                    };
                    let extra_note = if candidate_is_zalo_data(cand) {
                        "\r\nLưu ý Zalo: Không dùng chung với thư mục bộ cài %LocalAppData%\\Programs\\Zalo."
                    } else {
                        ""
                    };
                    set_text(
                        st.ad_detail,
                        &format!(
                            "Mục: {}\r\nNguồn: {}\r\nĐích khi phục hồi: {}\r\nDung lượng ước tính: {}\r\nCó sẵn: {}{}",
                            cand.name,
                            cand.source_path,
                            cand.target_rel_to_profile,
                            size_line,
                            cand.exists,
                            extra_note
                        ),
                    );
                }
            }
        } else if nm.idFrom == IDC_PATH_LIST as usize {
            if check_toggled && state_changed {
                if let Some(slot) = st.path_checked.get_mut(row as usize) {
                    *slot = (nmlv.uNewState >> 12) == 2;
                }
            }
            if row_selected {
                if let Some(val) = st.path_edited_entries.get(row as usize) {
                    set_text(st.path_edit_sel, val);
                }
            }
        }
    }
}
