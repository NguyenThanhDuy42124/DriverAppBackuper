use super::*;

impl AppUiState {
    pub unsafe fn rebuild_driver_rows(&mut self) {
        let pkg_map: HashMap<String, &DriverPackageEntry> = self
            .driver_packages
            .iter()
            .map(|p| (p.published_inf.to_ascii_lowercase(), p))
            .collect();

        let mut attached_rows = Vec::new();
        for d in &self.drivers {
            let pkg_opt = if !d.inf_name.is_empty() {
                pkg_map.get(&d.inf_name.to_ascii_lowercase()).copied()
            } else {
                None
            };
            let (group, is_virtual, reason) = if let Some(pkg) = pkg_opt {
                (
                    Some(pkg.group),
                    pkg.is_virtual_or_addon,
                    pkg.classification_reason.clone(),
                )
            } else if d.is_third_party {
                let virt = is_virtual_or_addon_package(
                    &d.device_name,
                    &d.provider_name,
                    &d.class_name,
                    std::slice::from_ref(&d.instance_id),
                );
                let g = if d.is_network {
                    DriverPackageGroup::Network
                } else if d.class_name.trim().is_empty()
                    || d.class_name.eq_ignore_ascii_case("Unknown")
                    || d.class_name.eq_ignore_ascii_case("Other devices")
                {
                    DriverPackageGroup::Unclassified
                } else {
                    DriverPackageGroup::NonNetworkThirdParty
                };
                (Some(g), virt, d.class_name.clone())
            } else {
                let g = if d.is_network {
                    Some(DriverPackageGroup::Network)
                } else {
                    None
                };
                (
                    g,
                    false,
                    if d.has_missing_driver {
                        "Thiết bị đang thiếu driver".to_string()
                    } else {
                        "Driver mặc định của Windows (inbox)".to_string()
                    },
                )
            };

            attached_rows.push(DriverRowItem {
                published_inf: d.inf_name.clone(),
                original_inf: d.original_inf_name.clone(),
                device_or_pkg_name: d.device_name.clone(),
                provider_name: d.provider_name.clone(),
                manufacturer: d.manufacturer.clone(),
                version: d.driver_version.clone(),
                date: d.driver_date.clone(),
                signer_name: d.signer_name.clone(),
                class_name: d.class_name.clone(),
                class_guid: d.class_guid.clone(),
                status_text: d.status.clone(),
                group,
                is_third_party: d.is_third_party,
                is_network: d.is_network || group == Some(DriverPackageGroup::Network),
                is_problem: d.is_problem,
                has_missing_driver: d.has_missing_driver,
                attached_to_device: true,
                is_virtual_or_addon: is_virtual,
                classification_reason: reason,
                hardware_ids: d.hardware_ids.clone(),
                instance_ids: vec![d.instance_id.clone()],
            });
        }

        let mut detached_rows = Vec::new();
        for p in &self.driver_packages {
            if !p.attached_to_device {
                detached_rows.push(DriverRowItem {
                    published_inf: p.published_inf.clone(),
                    original_inf: p.original_inf.clone(),
                    device_or_pkg_name: p.display_name.clone(),
                    provider_name: p.provider_name.clone(),
                    manufacturer: p.provider_name.clone(),
                    version: p.driver_version.clone(),
                    date: p.driver_date.clone(),
                    signer_name: p.signer_name.clone(),
                    class_name: p.class_name.clone(),
                    class_guid: p.class_guid.clone(),
                    status_text: "Chưa gắn thiết bị".to_string(),
                    group: Some(p.group),
                    is_third_party: true,
                    is_network: p.group == DriverPackageGroup::Network,
                    is_problem: false,
                    has_missing_driver: false,
                    attached_to_device: false,
                    is_virtual_or_addon: p.is_virtual_or_addon,
                    classification_reason: p.classification_reason.clone(),
                    hardware_ids: p.hardware_ids.clone(),
                    instance_ids: p.instance_ids.clone(),
                });
            }
        }

        attached_rows.extend(detached_rows);
        attached_rows.sort_by_key(|r| {
            if r.is_problem || r.has_missing_driver {
                (0u8, r.device_or_pkg_name.to_ascii_lowercase())
            } else if r.is_third_party && r.is_network {
                (1u8, r.device_or_pkg_name.to_ascii_lowercase())
            } else if r.is_third_party && r.attached_to_device {
                (2u8, r.device_or_pkg_name.to_ascii_lowercase())
            } else if r.is_third_party {
                (3u8, r.published_inf.to_ascii_lowercase())
            } else {
                (4u8, r.device_or_pkg_name.to_ascii_lowercase())
            }
        });
        self.driver_rows = attached_rows;
    }

    pub unsafe fn active_driver_scope(&self) -> DriverBackupScope {
        match combo_cur_sel(self.drv_combo_scope) {
            0 => DriverBackupScope::NetworkOnly,
            1 => DriverBackupScope::ThirdPartyNonNetwork,
            2 => DriverBackupScope::AllThirdParty,
            _ => DriverBackupScope::SelectedOnly,
        }
    }

    pub unsafe fn current_driver_export_plan(&self, out_dir: &Path) -> DriverExportPlan {
        let snapshot = DriverScanSnapshot {
            devices: self.drivers.clone(),
            store_packages: self.driver_packages.clone(),
        };
        let selected_infs: Vec<String> = self.selected_driver_infs.iter().cloned().collect();
        build_driver_export_plan(
            &snapshot,
            self.active_driver_scope(),
            &selected_infs,
            out_dir,
        )
    }

    fn build_driver_row_from_package(&self, pkg: &DriverPackageEntry) -> DriverRowItem {
        let matched: Vec<&DriverDeviceItem> = self
            .drivers
            .iter()
            .filter(|d| d.inf_name.eq_ignore_ascii_case(&pkg.published_inf))
            .collect();
        let status_text = if let Some(prob) = matched.iter().find(|d| d.is_problem) {
            prob.status.clone()
        } else if !matched.is_empty() {
            matched[0].status.clone()
        } else {
            "Chưa gắn thiết bị".to_string()
        };
        let manufacturer = matched
            .iter()
            .find(|d| !d.manufacturer.trim().is_empty())
            .map(|d| d.manufacturer.clone())
            .unwrap_or_else(|| pkg.provider_name.clone());
        let has_missing_driver = matched.iter().any(|d| d.has_missing_driver);

        DriverRowItem {
            published_inf: pkg.published_inf.clone(),
            original_inf: pkg.original_inf.clone(),
            device_or_pkg_name: pkg.display_name.clone(),
            provider_name: pkg.provider_name.clone(),
            manufacturer,
            version: pkg.driver_version.clone(),
            date: pkg.driver_date.clone(),
            signer_name: pkg.signer_name.clone(),
            class_name: pkg.class_name.clone(),
            class_guid: pkg.class_guid.clone(),
            status_text,
            group: Some(pkg.group),
            is_third_party: true,
            is_network: pkg.group == DriverPackageGroup::Network,
            is_problem: pkg.is_problem,
            has_missing_driver,
            attached_to_device: pkg.attached_to_device,
            is_virtual_or_addon: pkg.is_virtual_or_addon,
            classification_reason: pkg.classification_reason.clone(),
            hardware_ids: pkg.hardware_ids.clone(),
            instance_ids: pkg.instance_ids.clone(),
        }
    }

    pub unsafe fn update_driver_selection_label(&self) {
        let plan = self.current_driver_export_plan(Path::new(""));
        let export_cnt = plan.packages.len();
        let vis_cnt = self.visible_driver_indices.len();
        let checked_cnt = self.selected_driver_infs.len();
        let scope = self.active_driver_scope();
        let filter_idx = combo_cur_sel(self.drv_combo_filter);
        let has_query = !get_text(self.drv_edit_search).trim().is_empty();

        let txt = if export_cnt == 0 {
            self.tr("Không có gói phù hợp", "No matching packages")
                .to_string()
        } else if has_query || filter_idx > 0 || vis_cnt != export_cnt {
            format!(
                "{}: {} | {}: {} INF",
                self.tr("Đang xem", "Viewing"),
                vis_cnt,
                self.tr("Sẽ xuất", "Export"),
                export_cnt
            )
        } else if scope == DriverBackupScope::SelectedOnly {
            format!(
                "{}: {} {}",
                self.tr("Sẽ xuất", "Export"),
                export_cnt,
                self.tr("gói INF đã chọn", "selected INF")
            )
        } else {
            format!(
                "{}: {} INF ({}: {})",
                self.tr("Sẽ xuất", "Export"),
                export_cnt,
                self.tr("Đã chọn", "Checked"),
                checked_cnt
            )
        };
        set_text(self.drv_lbl_sel_count, &txt);
        EnableWindow(self.drv_btn_bk_sel, if export_cnt > 0 { 1 } else { 0 });
    }

    pub unsafe fn render_storage_combos(&mut self) {
        let exe_path = std::env::current_exe().ok();
        self.usb_candidates = discover_rescue_usb_candidates(
            &self.storage_drives,
            self.recent_usb.as_ref(),
            exe_path.as_deref(),
        );
        self.storage_f6_dir = find_best_storage_f6_dir(&self.usb_candidates);
        self.sdio_exe_path = find_best_sdio_exe(&self.usb_candidates);

        // Backup Wizard Drive Combo (ordered by rescue USB candidate priority)
        combo_reset(self.ov_wz_combo_drive);
        if self.usb_candidates.is_empty() {
            combo_add(
                self.ov_wz_combo_drive,
                self.tr("Không tìm thấy ổ đĩa ngoài", "No storage drive found"),
            );
            combo_set_sel(self.ov_wz_combo_drive, 0);
        } else {
            let sys_drive = std::env::var("SystemDrive")
                .unwrap_or_else(|_| "C:".to_string())
                .to_ascii_lowercase();
            for c in &self.usb_candidates {
                let mut tags = Vec::new();
                if c.matched_recent_serial || c.matched_recent_label {
                    tags.push(self.tr("Gần nhất", "Recent"));
                }
                if c.is_removable {
                    tags.push("USB");
                } else if c.drive_root.to_ascii_lowercase().starts_with(&sys_drive) {
                    tags.push(self.tr("Ổ Windows — tránh chọn nếu format", "Windows Drive"));
                } else {
                    tags.push(self.tr("Ổ đĩa", "Drive"));
                }
                if c.has_backups_dir {
                    tags.push("Backups");
                }
                if c.has_storage_f6_dir {
                    tags.push("Storage_F6");
                }
                if c.sdio_exe_path.is_some() {
                    tags.push("SDIO");
                }
                let serial_part = if c.volume_serial.is_empty() {
                    String::new()
                } else {
                    format!(" #{}", c.volume_serial)
                };
                let lbl = if c.label.is_empty() {
                    format!(
                        "{}{} [{}] (Trống {:.1}/{:.1} GB)",
                        c.drive_root,
                        serial_part,
                        tags.join(" | "),
                        c.free_gb,
                        c.total_gb
                    )
                } else {
                    format!(
                        "{} {}{} [{}] (Trống {:.1}/{:.1} GB)",
                        c.drive_root,
                        c.label,
                        serial_part,
                        tags.join(" | "),
                        c.free_gb,
                        c.total_gb
                    )
                };
                combo_add(self.ov_wz_combo_drive, &lbl);
            }
            combo_set_sel(self.ov_wz_combo_drive, 0);
            if self.backup_dest_dir.is_empty() {
                if let Some(best) = self.usb_candidates.first() {
                    self.backup_dest_dir = best.suggested_backup_dir.clone();
                    set_text(self.ov_wz_edit_dest, &self.backup_dest_dir);
                }
            }
        }

        // WinPE USB Combo (exclude selected Windows source drive if possible)
        combo_reset(self.ov_pe_combo_usb);
        let pe_dests: Vec<&StorageDriveInfo> = self
            .storage_drives
            .iter()
            .filter(|d| !d.is_system_drive || d.is_removable)
            .collect();
        if pe_dests.is_empty() {
            combo_add(
                self.ov_pe_combo_usb,
                self.tr(
                    "Chọn thư mục USB bằng nút bên phải...",
                    "Choose USB folder on the right...",
                ),
            );
            combo_set_sel(self.ov_pe_combo_usb, 0);
        } else {
            for d in &pe_dests {
                let kind = if d.is_removable {
                    "[USB]"
                } else {
                    "[Ổ dữ liệu]"
                };
                combo_add(
                    self.ov_pe_combo_usb,
                    &format!(
                        "{} {} {} (Trống {:.1} GB)",
                        d.drive_root, kind, d.label, d.free_gb
                    ),
                );
            }
            combo_set_sel(self.ov_pe_combo_usb, 0);
            if self.winpe_usb_dir.is_empty() {
                if let Some(best_usb) = self.usb_candidates.iter().find(|c| {
                    pe_dests
                        .iter()
                        .any(|d| d.drive_root.eq_ignore_ascii_case(&c.drive_root))
                }) {
                    self.winpe_usb_dir = best_usb.suggested_backup_dir.clone();
                } else if let Some(first) = pe_dests.first() {
                    self.winpe_usb_dir = format!("{}FastRestore_USB", first.drive_root);
                }
            }
        }
        self.update_winpe_pair_banner();
    }

    pub unsafe fn render_partitions(&mut self) {
        combo_reset(self.ov_pe_combo_part);
        if self.partitions.is_empty() {
            combo_add(
                self.ov_pe_combo_part,
                self.tr(
                    "Không phát hiện phân vùng Windows",
                    "No Windows partition found",
                ),
            );
        } else {
            for p in &self.partitions {
                let lbl = format!(
                    "{} [{}] {} {} • Trống {:.1} GB",
                    p.drive_root, p.volume_label, p.os_name, p.display_version, p.free_gb
                );
                combo_add(self.ov_pe_combo_part, &lbl);
            }
        }
        combo_set_sel(self.ov_pe_combo_part, 0);
        self.render_profiles_for_selected_partition();
    }

    pub unsafe fn render_profiles_for_selected_partition(&mut self) {
        combo_reset(self.ov_pe_combo_profile);
        let idx = combo_cur_sel(self.ov_pe_combo_part);
        if idx >= 0 {
            if let Some(part) = self.partitions.get(idx as usize) {
                if part.user_profiles.is_empty() {
                    combo_add(
                        self.ov_pe_combo_profile,
                        self.tr("Không có hồ sơ người dùng", "No user profile"),
                    );
                } else {
                    for prof in &part.user_profiles {
                        combo_add(self.ov_pe_combo_profile, &prof.username);
                    }
                }
            }
        }
        combo_set_sel(self.ov_pe_combo_profile, 0);
        self.update_winpe_pair_banner();
    }

    pub unsafe fn update_winpe_pair_banner(&self) {
        let pidx = combo_cur_sel(self.ov_pe_combo_part);
        let txt = if pidx >= 0 {
            if let Some(part) = self.partitions.get(pidx as usize) {
                let uidx = combo_cur_sel(self.ov_pe_combo_profile);
                let uname = if uidx >= 0 {
                    part.user_profiles
                        .get(uidx as usize)
                        .map(|u| u.username.as_str())
                        .unwrap_or("—")
                } else {
                    "—"
                };
                let usb = if self.winpe_usb_dir.is_empty() {
                    self.tr("(Chưa chọn USB)", "(No USB chosen)")
                } else {
                    &self.winpe_usb_dir
                };
                format!(
                    "{}: Windows trên {} ({}) • {}: {}   →   {}: {}",
                    self.tr("Nguồn", "Source"),
                    part.drive_root,
                    part.active_control_set,
                    self.tr("Hồ sơ", "Profile"),
                    uname,
                    self.tr("Đích USB", "USB Dest"),
                    usb
                )
            } else {
                self.tr(
                    "Chưa thấy ổ Windows nguồn",
                    "No Windows source drive selected",
                )
                .to_string()
            }
        } else {
            self.tr(
                "Chưa thấy ổ Windows nguồn",
                "No Windows source drive selected",
            )
            .to_string()
        };
        set_text(self.ov_pe_pair_banner, &txt);
    }

    pub unsafe fn render_opened_backup(&mut self) {
        self.is_populating = true;
        lv_clear(self.ov_op_list);
        let Some(info) = &self.bundle_inspect else {
            set_text(
                self.ov_op_path_lbl,
                self.tr(
                    "Chưa mở bản sao lưu nào — bấm 'Chọn bản khác...' để chọn thư mục USB.",
                    "No backup opened yet — click 'Open Another...' to pick a folder.",
                ),
            );
            EnableWindow(self.ov_op_btn_start, 0);
            self.is_populating = false;
            return;
        };
        set_text(
            self.ov_op_path_lbl,
            &format!(
                "{}: {}",
                self.tr("Đang mở bản sao lưu", "Opened backup"),
                info.bundle_dir
            ),
        );
        let rows = [
            (
                self.tr("Driver phần cứng", "Hardware Drivers"),
                if info.drivers_dir.is_some() {
                    format!("{} INF", info.driver_inf_count)
                } else {
                    self.tr("Không có", "Not included").to_string()
                },
                info.drivers_dir.is_some(),
                self.tr(
                    "Cài lại driver từ thư mục sao lưu qua PnPUtil.",
                    "Install saved drivers via PnPUtil.",
                ),
            ),
            (
                self.tr("Gói cứu mạng (LAN/Wi-Fi)", "Network Rescue Drivers"),
                if info.network_rescue_dir.is_some() || info.hardware_report_path.is_some() {
                    format!("{} INF", info.network_inf_count)
                } else {
                    self.tr("Không có", "Not included").to_string()
                },
                info.network_rescue_dir.is_some() || info.hardware_report_path.is_some(),
                self.tr(
                    "Ưu tiên nạp khi máy mới cài xong bị mất mạng.",
                    "Priority restore if Wi-Fi/LAN is missing.",
                ),
            ),
            (
                self.tr(
                    "Danh sách ứng dụng & bộ cài",
                    "App List & Offline Installers",
                ),
                if info.apps_manifest_path.is_some() {
                    format!(
                        "{} danh sách / {} bộ cài offline",
                        info.apps_count, info.app_installers_count
                    )
                } else {
                    self.tr("Không có", "Not included").to_string()
                },
                info.apps_manifest_path.is_some(),
                self.tr(
                    "Đối chiếu với máy mới, cài từ bộ cài offline trên USB hoặc WinGet.",
                    "Compare & install offline from USB installers or WinGet.",
                ),
            ),
            (
                self.tr("Dữ liệu & cấu hình ứng dụng", "App Data & Configs"),
                if info.app_data_manifest_path.is_some() {
                    format!("{} mục", info.app_data_count)
                } else {
                    self.tr("Không có", "Not included").to_string()
                },
                info.app_data_manifest_path.is_some(),
                self.tr(
                    "Khôi phục cấu hình an toàn (tự giữ bản gốc .bak).",
                    "Safe restore with automatic .bak fallback.",
                ),
            ),
            (
                self.tr("Biến môi trường PATH", "System/User PATH"),
                if info.path_backup_path.is_some() {
                    format!("{} mục", info.path_entries_count)
                } else {
                    self.tr("Không có", "Not included").to_string()
                },
                info.path_backup_path.is_some(),
                self.tr(
                    "Hợp nhất lại đường dẫn dòng lệnh (giữ REG_EXPAND_SZ).",
                    "Merge saved CLI paths (preserves REG_EXPAND_SZ).",
                ),
            ),
            (
                self.tr("Gói mã hóa Wi-Fi & SSH", "Encrypted Wi-Fi & SSH Vault"),
                if info.secrets_vault_path.is_some() {
                    self.tr("1 gói (.frvault)", "1 package (.frvault)")
                        .to_string()
                } else {
                    self.tr("Không có", "Not included").to_string()
                },
                info.secrets_vault_path.is_some(),
                self.tr(
                    "Giải mã bằng mật khẩu (Argon2id + AES-256-GCM; không cần DPAPI).",
                    "Unlock with password (Argon2id + AES-256-GCM; no DPAPI).",
                ),
            ),
        ];

        let mut any_avail = false;
        for (idx, (name, qty, avail, note)) in rows.iter().enumerate() {
            if *avail {
                any_avail = true;
            }
            let status = if *avail {
                self.tr("Sẵn sàng khôi phục", "Ready")
            } else {
                self.tr("Bỏ qua", "Empty")
            };
            let chk = *avail && self.opened_restore_picks[idx];
            lv_insert_row(
                self.ov_op_list,
                idx as i32,
                &[name, qty, status, note],
                Some(chk),
            );
        }
        EnableWindow(self.ov_op_btn_start, if any_avail { 1 } else { 0 });
        EnableWindow(self.ov_op_btn_open_vault, 1);
        EnableWindow(
            self.ov_op_btn_go_drv,
            if info.drivers_dir.is_some() || info.network_rescue_dir.is_some() {
                1
            } else {
                0
            },
        );
        EnableWindow(
            self.ov_op_btn_go_app,
            if info.apps_manifest_path.is_some() {
                1
            } else {
                0
            },
        );
        EnableWindow(
            self.ov_op_btn_go_appdata,
            if info.app_data_manifest_path.is_some() {
                1
            } else {
                0
            },
        );
        EnableWindow(
            self.ov_op_btn_go_path,
            if info.path_backup_path.is_some() {
                1
            } else {
                0
            },
        );
        self.is_populating = false;
    }

    pub unsafe fn render_drivers(&mut self) {
        let query = get_text(self.drv_edit_search).trim().to_ascii_lowercase();
        let filter_idx = combo_cur_sel(self.drv_combo_filter);
        let plan = self.current_driver_export_plan(Path::new(""));

        if filter_idx <= 0 {
            self.driver_rows = plan
                .packages
                .iter()
                .map(|pkg| self.build_driver_row_from_package(pkg))
                .collect();
        } else {
            self.rebuild_driver_rows();
        }

        self.focused_driver_idx = None;
        self.visible_driver_indices.clear();
        for (idx, r) in self.driver_rows.iter().enumerate() {
            if filter_idx == 2 && !(r.is_problem || r.has_missing_driver) {
                continue;
            }
            if !query.is_empty() {
                let hay = format!(
                    "{} {} {} {} {} {} {} {}",
                    r.device_or_pkg_name,
                    r.published_inf,
                    r.original_inf,
                    r.provider_name,
                    r.manufacturer,
                    r.class_name,
                    r.hardware_ids.join(" "),
                    r.instance_ids.join(" "),
                )
                .to_ascii_lowercase();
                if !hay.contains(&query) {
                    continue;
                }
            }
            self.visible_driver_indices.push(idx);
        }

        self.is_populating = true;
        lv_clear(self.drv_list);
        for (row, &row_idx) in self.visible_driver_indices.iter().enumerate() {
            let r = &self.driver_rows[row_idx];
            let inf_disp = if r.published_inf.is_empty() {
                self.tr("(Thiếu INF)", "(No INF)").to_string()
            } else if r.original_inf.is_empty()
                || r.original_inf.eq_ignore_ascii_case(&r.published_inf)
            {
                r.published_inf.clone()
            } else {
                format!("{} ({})", r.published_inf, r.original_inf)
            };
            let pv_disp = match (
                r.provider_name.trim().is_empty(),
                r.version.trim().is_empty(),
            ) {
                (false, false) => format!("{} | {}", r.provider_name, r.version),
                (false, true) => r.provider_name.clone(),
                (true, false) => r.version.clone(),
                (true, true) => "—".to_string(),
            };
            let mut state_parts: Vec<&str> = Vec::new();
            match r.group {
                Some(DriverPackageGroup::Network) => {
                    state_parts.push(self.tr("Mạng (LAN/Wi-Fi)", "Network (LAN/Wi-Fi)"));
                }
                Some(DriverPackageGroup::NonNetworkThirdParty) => {
                    if r.is_virtual_or_addon {
                        state_parts
                            .push(self.tr("Ngoài mạng (Ảo/bổ sung)", "Non-net (Virtual/Add-on)"));
                    } else {
                        state_parts.push(self.tr("Ngoài mạng (bên thứ 3)", "Non-net (3rd-party)"));
                    }
                }
                Some(DriverPackageGroup::Unclassified) => {
                    state_parts.push(self.tr("Chưa xác định nhóm", "Unclassified"));
                }
                None => {
                    if !r.is_third_party {
                        state_parts.push(self.tr("Mặc định Windows", "Windows Inbox"));
                    }
                }
            }
            if !r.attached_to_device {
                state_parts.push(self.tr("Chưa gắn thiết bị", "Detached"));
            } else if r.has_missing_driver {
                state_parts.push(self.tr("Thiếu driver", "Missing driver"));
            } else if r.is_problem {
                state_parts.push(self.tr("Lỗi thiết bị", "Problem"));
            } else if r.status_text.eq_ignore_ascii_case("Started") {
                state_parts.push(self.tr("Đang chạy", "Active"));
            } else if !r.status_text.is_empty() {
                state_parts.push(&r.status_text);
            }
            let state_str = state_parts.join(" | ");
            let checked = r.is_third_party
                && !r.published_inf.is_empty()
                && self
                    .selected_driver_infs
                    .contains(&r.published_inf.to_ascii_lowercase());
            lv_insert_row(
                self.drv_list,
                row as i32,
                &[&r.device_or_pkg_name, &inf_disp, &pv_disp, &state_str],
                Some(checked),
            );
        }
        self.is_populating = false;
        self.update_driver_selection_label();
        if self.visible_driver_indices.is_empty() {
            let empty_msg = if plan.packages.is_empty() {
                self.tr(
                    "Không có gói phù hợp trong phạm vi đang chọn.",
                    "No matching driver packages in the active scope.",
                )
                .to_string()
            } else {
                format!(
                    "Không có gói nào khớp bộ lọc/tìm kiếm (phạm vi vẫn sẽ xuất {} gói INF).",
                    plan.packages.len()
                )
            };
            set_text(self.drv_detail, &empty_msg);
        } else if let Some(&first_idx) = self.visible_driver_indices.first() {
            self.focused_driver_idx = Some(first_idx);
            let row_copy = self.driver_rows[first_idx].clone();
            self.update_driver_detail(&row_copy);
        }
    }

    pub unsafe fn update_driver_detail(&self, r: &DriverRowItem) {
        let sys_mfg = self
            .system_info
            .as_ref()
            .map(|s| s.manufacturer.as_str())
            .unwrap_or("");
        let hw_first = r.hardware_ids.first().map(String::as_str).unwrap_or("");
        let hints = if hw_first.is_empty() {
            Vec::new()
        } else {
            build_lookup_hints(sys_mfg, hw_first)
        };
        let grp_label = match r.group {
            Some(DriverPackageGroup::Network) => {
                self.tr("Chỉ driver mạng (LAN/Wi-Fi)", "Network (LAN/Wi-Fi)")
            }
            Some(DriverPackageGroup::NonNetworkThirdParty) if r.is_virtual_or_addon => self.tr(
                "Driver bên thứ ba ngoài mạng (Ảo/bổ sung — vd. VB-Audio)",
                "3rd-party non-network (Virtual/Add-on)",
            ),
            Some(DriverPackageGroup::NonNetworkThirdParty) => {
                self.tr("Driver bên thứ ba ngoài mạng", "3rd-party non-network")
            }
            Some(DriverPackageGroup::Unclassified) => self.tr(
                "Chưa xác định nhóm (không tự xếp vào ngoài mạng)",
                "Unclassified (excluded from non-network)",
            ),
            None => self.tr("Mặc định Windows / Khác", "Windows Inbox / Other"),
        };
        let inf_str = if r.published_inf.is_empty() {
            self.tr("(Thiếu driver)", "(No INF)")
        } else {
            r.published_inf.as_str()
        };
        let hw_str = if r.hardware_ids.is_empty() {
            self.tr(
                "(Không có — gói trong Driver Store chưa gắn thiết bị)",
                "(None — detached Driver Store package)",
            )
            .to_string()
        } else {
            r.hardware_ids.join(" | ")
        };
        let inst_str = if r.instance_ids.is_empty() {
            "—".to_string()
        } else {
            r.instance_ids.join(" | ")
        };
        let mut txt = format!(
            "Thiết bị / Gói: {} | Class: {} {}\r\nINF phát hành: {} | INF gốc: {} | Nhóm: {} ({})\r\nNhà cung cấp: {} | Hãng: {} | Phiên bản: {} ({}) | Chữ ký: {}\r\nPhân tích nhóm: {}\r\nHardware IDs: {}\r\nInstance IDs: {}\r\n",
            r.device_or_pkg_name,
            if r.class_name.is_empty() { "—" } else { &r.class_name },
            r.class_guid,
            inf_str,
            if r.original_inf.is_empty() { "—" } else { &r.original_inf },
            grp_label,
            if r.attached_to_device { "Đã gắn thiết bị" } else { "Chưa gắn thiết bị" },
            if r.provider_name.is_empty() { "—" } else { &r.provider_name },
            if r.manufacturer.is_empty() { "—" } else { &r.manufacturer },
            if r.version.is_empty() { "—" } else { &r.version },
            if r.date.is_empty() { "—" } else { &r.date },
            if r.signer_name.is_empty() { "—" } else { &r.signer_name },
            r.classification_reason,
            hw_str,
            inst_str,
        );
        for h in hints {
            txt.push_str(&format!("- {}: {}\r\n", h.label, h.url));
        }
        txt.push_str("Lưu ý: Nạp driver dùng PnPUtil/DISM/Drvload (không tắt kiểm tra chữ ký). Wi-Fi trong WinPE phụ thuộc gói thành phần sẵn có của bản PE.");
        set_text(self.drv_detail, &txt);
    }

    pub unsafe fn render_scoop_picker(&self) {
        combo_reset(self.app_combo_scoop_pick);
        if self.scoop_results.is_empty() {
            combo_add(
                self.app_combo_scoop_pick,
                self.tr("Bấm Tìm kho gói...", "Click Search Catalog..."),
            );
            combo_set_sel(self.app_combo_scoop_pick, 0);
            return;
        }
        for s in &self.scoop_results {
            let tag = if s.manual_only {
                self.tr("Cài thủ công", "Manual")
            } else {
                self.tr("Đã kiểm thử", "Tested")
            };
            combo_add(
                self.app_combo_scoop_pick,
                &format!("{} v{} [{}]", s.name, s.version, tag),
            );
        }
        combo_set_sel(self.app_combo_scoop_pick, 0);
    }

    pub fn format_scoop_entry_detail(&self, s: &ScoopSearchEntry) -> String {
        let status_tag = if s.manual_only {
            self.tr("Cài thủ công", "Manual install")
        } else {
            self.tr("Đã kiểm thử (tự động)", "Tested supported")
        };
        format!(
            "Gói Scoop: [{}] {} v{} ({}, {})\r\nTrạng thái: {} — {}\r\nURL: {}\r\nSHA-256: {}\r\nScript: {} | Phụ thuộc: {}\r\nTrang chủ: {}",
            s.bucket,
            s.name,
            s.version,
            s.architecture,
            s.installer_type,
            status_tag,
            s.support_reason,
            s.url.as_deref().unwrap_or("Không có URL"),
            s.hash.as_deref().unwrap_or("Không có SHA-256"),
            if s.has_scripts { "Có" } else { "Không" },
            if s.depends.is_empty() {
                "Không".to_string()
            } else {
                s.depends.join(", ")
            },
            s.homepage,
        )
    }

    pub unsafe fn render_apps(&mut self) {
        let query = get_text(self.app_edit_search).trim().to_ascii_lowercase();
        let src_idx = combo_cur_sel(self.app_combo_src);
        let st_idx = combo_cur_sel(self.app_combo_status);
        self.visible_app_indices.clear();

        for (idx, a) in self.apps.iter().enumerate() {
            match src_idx {
                1 if !a.source.eq_ignore_ascii_case("winget") => continue,
                2 if !a.source.eq_ignore_ascii_case("scoop") => continue,
                3 if !a.source.eq_ignore_ascii_case("registry") => continue,
                4 if !a.source.eq_ignore_ascii_case("msstore") => continue,
                _ => {}
            }
            match st_idx {
                1 if a.compare_status != CompareStatus::Installed => continue,
                2 if a.compare_status != CompareStatus::NotInstalled => continue,
                3 if a.compare_status != CompareStatus::VersionMismatch => continue,
                4 if a.compare_status != CompareStatus::Unverified => continue,
                _ => {}
            }
            if !query.is_empty() {
                let hay =
                    format!("{} {} {} {}", a.name, a.id, a.source, a.version).to_ascii_lowercase();
                if !hay.contains(&query) {
                    continue;
                }
            }
            self.visible_app_indices.push(idx);
        }

        self.is_populating = true;
        lv_clear(self.app_list);
        for (row, &app_idx) in self.visible_app_indices.iter().enumerate() {
            let a = &self.apps[app_idx];
            let ver_str = if !a.installed_version.is_empty() && a.installed_version != a.version {
                format!("{} -> máy: {}", a.version, a.installed_version)
            } else {
                a.version.clone()
            };
            let status_str = match a.compare_status {
                CompareStatus::Installed => self.tr("Đã cài", "Installed"),
                CompareStatus::NotInstalled => self.tr("Chưa cài", "Not installed"),
                CompareStatus::VersionMismatch => self.tr("Khác phiên bản", "Version mismatch"),
                CompareStatus::Unverified => self.tr("Chưa xác minh", "Unverified"),
            };
            let off_str = a
                .installer_rel_path
                .as_deref()
                .or(a.installer_abs_path.as_deref())
                .or(a.download_reason.as_deref())
                .or(a.ineligible_reason.as_deref())
                .unwrap_or("—");
            let checked = self.selected_app_ids.contains(&a.id);
            lv_insert_row(
                self.app_list,
                row as i32,
                &[&a.name, &a.id, &ver_str, &a.source, status_str, off_str],
                Some(checked),
            );
        }
        self.is_populating = false;
        self.update_install_dir_gate();
    }

    pub unsafe fn update_install_dir_gate(&self) {
        let any_custom = self
            .apps
            .iter()
            .any(|a| self.selected_app_ids.contains(&a.id) && a.supports_custom_install_dir);
        EnableWindow(self.app_btn_pick_inst, if any_custom { 1 } else { 0 });
        if !any_custom {
            set_text(
                self.app_edit_inst_dir,
                self.tr(
                    "(Chỉ bật khi gói đã chọn hỗ trợ chọn nơi cài)",
                    "(Enabled only if selected package allows custom dir)",
                ),
            );
        }
    }

    pub unsafe fn render_app_data(&mut self) {
        self.is_populating = true;
        lv_clear(self.ad_list);
        if self.ad_mode_restore {
            for (row, prev) in self.ad_restore_items.iter().enumerate() {
                let cat = match prev.item.category {
                    AppDataCategory::AppConfig => self.tr("Cấu hình app", "App Config"),
                    AppDataCategory::ReferenceDoc => self.tr("Tài liệu / Xuất", "Reference Doc"),
                };
                let info = format!(
                    "{} tệp ({})",
                    prev.item.file_count,
                    format_human_bytes(prev.item.size_bytes)
                );
                let status = if !prev.backup_exists {
                    self.tr("Thiếu bản sao lưu", "Missing backup")
                } else if prev.target_already_exists {
                    self.tr("Đang có (tạo .bak)", "Exists (.bak safe)")
                } else {
                    self.tr("Sẵn sàng phục hồi", "Ready")
                };
                let chk = prev.backup_exists && self.ad_checked_restore.contains(&prev.item.id);
                lv_insert_row(
                    self.ad_list,
                    row as i32,
                    &[&prev.item.name, cat, &info, &prev.target_dest_path, status],
                    Some(chk),
                );
            }
        } else {
            for (row, cand) in self.ad_candidates.iter().enumerate() {
                let cat = match cand.category {
                    AppDataCategory::AppConfig => self.tr("Cấu hình app", "App Config"),
                    AppDataCategory::ReferenceDoc => self.tr("Tài liệu / Xuất", "Reference Doc"),
                };
                let kind_txt = if cand.is_dir {
                    self.tr("Thư mục", "Folder")
                } else {
                    self.tr("Tệp", "File")
                };
                let status = if cand.exists {
                    self.tr("Có sẵn", "Available")
                } else {
                    self.tr("Không có", "Not found")
                };
                let src_stat = match (cand.size_bytes, cand.file_count) {
                    (Some(b), Some(f)) => {
                        format!("{} ({f} tệp) — {}", format_human_bytes(b), cand.source_path)
                    }
                    (Some(b), None) => {
                        format!("{} — {}", format_human_bytes(b), cand.source_path)
                    }
                    _ => cand.source_path.clone(),
                };
                let dest_rel = format!("{} ({})", cand.target_rel_to_profile, kind_txt);
                let chk = cand.exists && self.ad_checked_candidates.contains(&cand.id);
                lv_insert_row(
                    self.ad_list,
                    row as i32,
                    &[&cand.name, cat, &src_stat, &dest_rel, status],
                    Some(chk),
                );
            }
        }
        self.is_populating = false;
    }

    pub unsafe fn render_path_preview(&mut self) {
        self.is_populating = true;
        lv_clear(self.path_list);
        if let Some(prev) = &self.path_preview {
            for (row, item) in prev.items.iter().enumerate() {
                let st = match item.status {
                    PathPreviewStatus::AlreadyPresent => self.tr("Đã có", "Present"),
                    PathPreviewStatus::MissingDir => self.tr("Chưa thấy thư mục", "Missing dir"),
                    PathPreviewStatus::NeedsRemap => self.tr("Cần sửa đường dẫn", "Needs remap"),
                    PathPreviewStatus::ReadyToAdd => self.tr("Sẵn sàng thêm", "Ready"),
                };
                let raw = self
                    .path_edited_entries
                    .get(row)
                    .map(String::as_str)
                    .unwrap_or(&item.raw_entry);
                let chk = self
                    .path_checked
                    .get(row)
                    .copied()
                    .unwrap_or(item.selected_by_default);
                let idx_s = (row + 1).to_string();
                lv_insert_row(
                    self.path_list,
                    row as i32,
                    &[&idx_s, raw, &item.expanded_entry, st, &item.note],
                    Some(chk),
                );
            }
            set_text(
                self.path_detail,
                &format!(
                    "Kiểu Registry: {} | Số mục hiện tại: {}\r\nGiá trị gốc: {}",
                    prev.current_reg_type,
                    prev.current_entries.len(),
                    prev.current_raw_value
                ),
            );
        } else if let Some(snap) = &self.current_path_snap {
            let scope_snap = if self.path_scope == PathScope::User {
                &snap.user_path
            } else {
                &snap.system_path
            };
            for (row, entry) in scope_snap.entries.iter().enumerate() {
                let idx_s = (row + 1).to_string();
                lv_insert_row(
                    self.path_list,
                    row as i32,
                    &[&idx_s, entry, "", "Hiện tại", &scope_snap.reg_type],
                    Some(false),
                );
            }
            set_text(
                self.path_detail,
                &format!(
                    "PATH hiện tại ({:?}) — Kiểu: {}\r\n{}",
                    scope_snap.scope, scope_snap.reg_type, scope_snap.raw_value
                ),
            );
        }
        self.is_populating = false;
        let is_sys = self.path_scope == PathScope::System;
        ShowWindow(self.path_chk_sys, if is_sys { SW_SHOW } else { SW_HIDE });
        EnableWindow(
            self.path_btn_undo,
            if self.path_scope == PathScope::User && self.last_undo_path.is_some() {
                1
            } else {
                0
            },
        );
        self.layout();
    }
}
