#[cfg(not(windows))]
pub fn run_native_ui() -> i32 {
    0
}

#[cfg(windows)]
pub fn run_native_ui() -> i32 {
    win32_entry::run()
}

#[cfg(windows)]
pub(in crate::ui_win32) use crate::app_data::{
    backup_app_data, candidate_is_zalo_data, default_zalo_user_data_dir, find_running_zalo_pids,
    format_human_bytes, is_blocked_app_data_path, load_app_data_manifest, make_custom_candidate,
    make_zalo_data_candidate, restore_app_data_items, scan_app_data_presets,
    terminate_zalo_processes,
};
#[cfg(windows)]
pub(in crate::ui_win32) use crate::apps::{
    add_cli_dir_to_user_path_and_reverify, download_scoop_package, load_app_backup_and_compare,
    load_curated_tested_scoop_catalog, restore_apps, save_apps_manifest_v2, search_scoop_catalog,
    verify_cli_commands_for_app, verify_offline_installers,
};
#[cfg(windows)]
pub(in crate::ui_win32) use crate::bundle::{
    count_available_app_installers, create_full_backup_bundle, inspect_backup_bundle,
    FullBackupRequest,
};
#[cfg(windows)]
pub(in crate::ui_win32) use crate::drivers::{
    build_driver_export_plan, build_lookup_hints, export_drivers_with_elevation_if_needed,
    export_network_rescue_report, is_virtual_or_addon_package, list_devices, list_driver_snapshot,
    restore_drivers_with_elevation, scope_to_wire_str,
};
#[cfg(windows)]
pub(in crate::ui_win32) use crate::elevation::relaunch_as_admin;
#[cfg(windows)]
pub(in crate::ui_win32) use crate::logger::AppLogger;
#[cfg(windows)]
pub(in crate::ui_win32) use crate::models::{
    AppDataCategory, AppDataManifest, AppDataRestorePreviewItem, AppDataSourceCandidate, AppEntry,
    AppInstallRequestItem, BundleInspectResult, CliPathCheckItem, CompareStatus, DriverBackupScope,
    DriverDeviceItem, DriverExportPlan, DriverExportStatus, DriverPackageEntry, DriverPackageGroup,
    DriverScanSnapshot, IntegrityState, PathBackupSnapshot, PathPreviewResult, PathPreviewStatus,
    PathScope, RecentUsbSelection, RescueUsbCandidate, RuntimeMode, ScoopSearchEntry,
    SshFileCandidate, StorageDriveInfo, SystemInfo, UserProfileInfo, WifiProfileCandidate,
    WindowsPartitionInfo,
};
#[cfg(windows)]
pub(in crate::ui_win32) use crate::path_env::{
    apply_system_path_merge_with_elevation, apply_user_path_merge, capture_path_snapshot,
    load_path_backup, preview_path_restore, save_path_backup, undo_user_path_from_snapshot,
};
#[cfg(windows)]
pub(in crate::ui_win32) use crate::system::{get_system_info, open_folder_safe, open_official_url};
#[cfg(windows)]
pub(in crate::ui_win32) use crate::usb_rescue::{
    build_recent_selection_for_dest, discover_rescue_usb_candidates, find_best_sdio_exe,
    find_best_storage_f6_dir, launch_sdio_offline, load_recent_usb_selection,
    probe_directory_writable, save_recent_usb_selection,
};
#[cfg(windows)]
pub(in crate::ui_win32) use crate::vault::{
    create_encrypted_vault_package, list_ssh_candidates, list_wifi_profiles,
    load_and_decrypt_vault, restore_vault_payload_to_target, VAULT_DEFAULT_FILE_NAME,
};
#[cfg(windows)]
pub(in crate::ui_win32) use crate::winpe::{
    backup_offline_hives_with_elevation_if_needed, discover_windows_partitions,
    dism_export_with_elevation_if_needed, dism_inject_with_elevation_if_needed,
    list_storage_drives, run_drvload,
};
#[cfg(windows)]
pub(in crate::ui_win32) use std::collections::{HashMap, HashSet};
#[cfg(windows)]
pub(in crate::ui_win32) use std::ffi::OsStr;
#[cfg(windows)]
pub(in crate::ui_win32) use std::os::windows::ffi::OsStrExt;
#[cfg(windows)]
pub(in crate::ui_win32) use std::path::{Path, PathBuf};
#[cfg(windows)]
pub(in crate::ui_win32) use std::sync::{mpsc, Arc};
#[cfg(windows)]
pub(in crate::ui_win32) use windows_sys::Win32::Foundation::{
    HWND, LPARAM, LRESULT, RECT, SIZE, WPARAM,
};
#[cfg(windows)]
pub(in crate::ui_win32) use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawFocusRect, DrawTextW, EndPaint, FillRect,
    FrameRect, GetDC, GetStockObject, GetTextExtentPoint32W, InvalidateRect, RedrawWindow,
    ReleaseDC, RoundRect, SelectObject, SetBkColor, SetBkMode, SetTextColor, DEFAULT_CHARSET,
    DEFAULT_GUI_FONT, DT_CALCRECT, DT_CENTER, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, HBRUSH,
    HFONT, OPAQUE, PAINTSTRUCT, PS_SOLID, RDW_ALLCHILDREN, RDW_INVALIDATE, SRCCOPY, TRANSPARENT,
};
#[cfg(windows)]
pub(in crate::ui_win32) use windows_sys::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
};
#[cfg(windows)]
pub(in crate::ui_win32) use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
#[cfg(windows)]
pub(in crate::ui_win32) use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_OVERWRITEPROMPT,
    OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
#[cfg(windows)]
pub(in crate::ui_win32) use windows_sys::Win32::UI::Controls::{
    InitCommonControlsEx, DRAWITEMSTRUCT, ICC_LISTVIEW_CLASSES, ICC_PROGRESS_CLASS,
    ICC_STANDARD_CLASSES, ICC_TAB_CLASSES, INITCOMMONCONTROLSEX, LVCFMT_LEFT, LVCOLUMNW,
    LVIF_STATE, LVIF_TEXT, LVIS_SELECTED, LVIS_STATEIMAGEMASK, LVITEMW, LVM_DELETEALLITEMS,
    LVM_GETNEXTITEM, LVM_INSERTCOLUMNW, LVM_INSERTITEMW, LVM_SETEXTENDEDLISTVIEWSTYLE,
    LVM_SETITEMSTATE, LVM_SETITEMTEXTW, LVNI_SELECTED, LVN_ITEMCHANGED, LVS_EX_CHECKBOXES,
    LVS_EX_DOUBLEBUFFER, LVS_EX_FULLROWSELECT, LVS_REPORT, LVS_SHOWSELALWAYS, LVS_SINGLESEL, NMHDR,
    NMLISTVIEW, PBM_SETPOS, PROGRESS_CLASSW, TCIF_TEXT, TCITEMW, TCM_GETCURSEL, TCM_INSERTITEMW,
    TCM_SETCURSEL, TCN_SELCHANGE, WC_LISTVIEWW, WC_TABCONTROLW,
};
#[cfg(windows)]
pub(in crate::ui_win32) use windows_sys::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
#[cfg(windows)]
pub(in crate::ui_win32) use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, SetFocus,
};
#[cfg(windows)]
pub(in crate::ui_win32) use windows_sys::Win32::UI::Shell::{
    SHBrowseForFolderW, SHGetPathFromIDListW, BIF_EDITBOX, BIF_NEWDIALOGSTYLE,
    BIF_RETURNONLYFSDIRS, BROWSEINFOW,
};
#[cfg(windows)]
pub(in crate::ui_win32) use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, EnumChildWindows, GetClientRect,
    GetMessageW, GetWindowLongPtrW, GetWindowTextLengthW, GetWindowTextW, IsDialogMessageW,
    LoadCursorW, LoadIconW, MessageBoxW, MoveWindow, PostMessageW, PostQuitMessage,
    RegisterClassExW, SendMessageW, SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow,
    TranslateMessage, BS_AUTOCHECKBOX, BS_OWNERDRAW, CBN_SELCHANGE, CBS_DROPDOWNLIST, EN_CHANGE,
    ES_AUTOHSCROLL, ES_AUTOVSCROLL, ES_MULTILINE, ES_READONLY, GWLP_USERDATA, HMENU, IDC_ARROW,
    IDNO, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONWARNING, MB_YESNO, MB_YESNOCANCEL, MSG,
    SWP_NOACTIVATE, SWP_NOZORDER, SW_HIDE, SW_SHOW, WM_APP, WM_COMMAND, WM_CREATE, WM_CTLCOLORBTN,
    WM_CTLCOLORSTATIC, WM_DESTROY, WM_DRAWITEM, WM_ERASEBKGND, WM_NOTIFY, WM_PAINT, WM_SETFONT,
    WM_SIZE, WNDCLASSEXW, WS_BORDER, WS_CHILD, WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW, WS_TABSTOP,
    WS_VISIBLE, WS_VSCROLL,
};
#[cfg(windows)]
pub(in crate::ui_win32) use zeroize::Zeroizing;

#[cfg(windows)]
mod actions_overview;
#[cfg(windows)]
mod actions_tabs;
#[cfg(windows)]
mod controls;
#[cfg(windows)]
mod events;
#[cfg(windows)]
mod ids;
#[cfg(windows)]
mod lang;
#[cfg(windows)]
mod layout;
#[cfg(windows)]
mod layout_tabs;
#[cfg(windows)]
mod render;
#[cfg(windows)]
mod state;
#[cfg(windows)]
mod vault_dialogs;
#[cfg(windows)]
mod win32_helpers;

#[cfg(windows)]
pub(in crate::ui_win32) use actions_overview::*;
#[cfg(windows)]
pub(in crate::ui_win32) use actions_tabs::*;
#[cfg(windows)]
pub(in crate::ui_win32) use controls::*;
#[cfg(windows)]
pub(in crate::ui_win32) use ids::*;
#[cfg(windows)]
pub(in crate::ui_win32) use state::*;
#[cfg(windows)]
pub(in crate::ui_win32) use vault_dialogs::*;
#[cfg(windows)]
pub(in crate::ui_win32) use win32_helpers::*;

#[cfg(windows)]
pub(in crate::ui_win32) unsafe fn on_command(st: &mut AppUiState, id: i32, code: u32) {
    if !handle_overview_command(st, id, code) {
        handle_tab_command(st, id, code);
    }
}

#[cfg(windows)]
mod win32_entry {
    use super::*;

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppUiState;
        match msg {
            WM_CREATE => {
                let cs =
                    &*(lparam as *const windows_sys::Win32::UI::WindowsAndMessaging::CREATESTRUCTW);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
                0
            }
            WM_SIZE => {
                if !ptr.is_null() {
                    (*ptr).layout();
                }
                0
            }
            WM_DPICHANGED_U => {
                if !ptr.is_null() {
                    let st = &mut *ptr;
                    if st.dpi_override.is_none() {
                        let new_dpi = ((wparam & 0xFFFF) as i32).clamp(96, 288);
                        st.rebuild_fonts(new_dpi);
                    }
                    if lparam != 0 {
                        let rc = &*(lparam as *const RECT);
                        SetWindowPos(
                            hwnd,
                            std::ptr::null_mut(),
                            rc.left,
                            rc.top,
                            rc.right - rc.left,
                            rc.bottom - rc.top,
                            SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                    }
                    st.layout();
                }
                0
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                if !ptr.is_null() {
                    let st = &*ptr;
                    let mut rc: RECT = std::mem::zeroed();
                    GetClientRect(hwnd, &mut rc);
                    let w = (rc.right - rc.left).max(1);
                    let h = (rc.bottom - rc.top).max(1);
                    let mem_dc = CreateCompatibleDC(hdc);
                    if !mem_dc.is_null() {
                        let bmp = CreateCompatibleBitmap(hdc, w, h);
                        if !bmp.is_null() {
                            let old_bmp = SelectObject(mem_dc, bmp as _);
                            paint_surface(mem_dc, &rc, st);
                            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
                            SelectObject(mem_dc, old_bmp);
                            DeleteObject(bmp as _);
                        } else {
                            paint_surface(hdc, &rc, st);
                        }
                        DeleteDC(mem_dc);
                    } else {
                        paint_surface(hdc, &rc, st);
                    }
                }
                EndPaint(hwnd, &ps);
                0
            }
            WM_DRAWITEM => {
                if !ptr.is_null() && lparam != 0 {
                    let dis = &*(lparam as *const DRAWITEMSTRUCT);
                    draw_owner_item(&*ptr, dis);
                }
                1
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                if !ptr.is_null() {
                    let st = &*ptr;
                    let child_hwnd = lparam as HWND;
                    let cid = windows_sys::Win32::UI::WindowsAndMessaging::GetDlgCtrlID(child_hwnd);
                    let (bg, br) = if st.warn_ctrls.contains(&cid) {
                        (COL_WARN_BG, st.br_warn)
                    } else if st.info_ctrls.contains(&cid) {
                        (COL_INFO_BG, st.br_info)
                    } else if st.surface_ctrls.contains(&cid) {
                        (COL_BG_SURFACE, st.br_surface)
                    } else if st.subtle_ctrls.contains(&cid) {
                        (COL_BG_SUBTLE, st.br_subtle)
                    } else {
                        (COL_BG_WINDOW, st.br_window)
                    };
                    let fg = if cid == IDC_OV_PE_ALERT
                        || (st.warn_ctrls.contains(&cid) && cid == IDC_OV_WZ_DRIVE_HELP)
                    {
                        COL_WARN_FG
                    } else if cid == IDC_OV_PE_PAIR_BANNER {
                        COL_INFO_FG
                    } else if matches!(
                        cid,
                        IDC_OV_SUBTITLE
                            | IDC_OV_HOME_BK_DESC
                            | IDC_OV_HOME_RS_DESC
                            | IDC_OV_HOME_PE_DESC
                            | IDC_OV_HOME_STATE_NOTE
                            | IDC_OV_WZ_CONTENT_HELP
                            | IDC_OV_OP_HELP
                            | IDC_OV_PE_HELP
                            | IDC_APP_LBL_ONLINE
                    ) {
                        COL_MUTED
                    } else {
                        COL_INK
                    };
                    let hdc = wparam as _;
                    SetBkMode(hdc, OPAQUE as i32);
                    SetBkColor(hdc, bg);
                    SetTextColor(hdc, fg);
                    return br as LRESULT;
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_COMMAND => {
                if !ptr.is_null() {
                    let id = (wparam & 0xFFFF) as i32;
                    let code = ((wparam >> 16) & 0xFFFF) as u32;
                    on_command(&mut *ptr, id, code);
                }
                0
            }
            WM_NOTIFY => {
                if !ptr.is_null() {
                    on_notify(&mut *ptr, lparam);
                }
                0
            }
            WM_APP_EVENT => {
                if !ptr.is_null() {
                    (*ptr).handle_worker_events();
                }
                0
            }
            WM_APP_REFRESH_DRIVERS => {
                if !ptr.is_null() {
                    let st = &mut *ptr;
                    st.render_drivers();
                    st.layout();
                }
                0
            }
            WM_DESTROY => {
                if !ptr.is_null() {
                    let st = &*ptr;
                    for f in [
                        st.font_body,
                        st.font_bold,
                        st.font_section,
                        st.font_title,
                        st.font_small,
                    ] {
                        DeleteObject(f as _);
                    }
                    for b in [
                        st.br_window,
                        st.br_surface,
                        st.br_subtle,
                        st.br_warn,
                        st.br_info,
                        st.br_err,
                    ] {
                        DeleteObject(b as _);
                    }
                }
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    pub fn run() -> i32 {
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
            let icc = INITCOMMONCONTROLSEX {
                dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_TAB_CLASSES
                    | ICC_LISTVIEW_CLASSES
                    | ICC_PROGRESS_CLASS
                    | ICC_STANDARD_CLASSES,
            };
            InitCommonControlsEx(&icc);

            let opts = parse_preview_cli_opts();
            let hinst = GetModuleHandleW(std::ptr::null());
            let class_name = to_wide_null("FastRestoreMainWnd");
            let icon = LoadIconW(hinst, std::ptr::without_provenance::<u16>(1));
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: 0,
                lpfnWndProc: Some(wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinst,
                hIcon: icon,
                hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
                hbrBackground: CreateSolidBrush(COL_BG_WINDOW),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
                hIconSm: icon,
            };
            RegisterClassExW(&wc);

            let title = to_wide_null("FastRestore");
            let mut state = Box::new(create_initial_state(opts.dpi_override));
            let raw_state: *mut AppUiState = &mut *state;

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
                60,
                40,
                opts.win_w,
                opts.win_h,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                raw_state.cast(),
            );
            state.hwnd = hwnd;

            let dpi = state.effective_dpi();
            state.rebuild_fonts(dpi);

            build_controls(&mut state);
            if let Some(lang) = opts.lang {
                state.lang = lang;
                combo_set_sel(state.combo_lang, if lang == Lang::En { 1 } else { 0 });
            }
            if let Some(pe) = opts.mode_winpe {
                state.force_winpe_view = pe;
                combo_set_sel(state.combo_mode, if pe { 1 } else { 0 });
            }
            if opts.tab > 0 {
                state.active_tab = opts.tab;
                SendMessageW(state.tab_ctrl, TCM_SETCURSEL, opts.tab, 0);
            }

            state.apply_language();
            state.show_active_tab();
            state.layout();

            let tx_log = state.tx.clone();
            let tx_prog = state.tx.clone();
            let hwnd_num = hwnd as isize;
            state.logger.set_sinks(
                Box::new(move |ts, lvl, msg| {
                    let _ = tx_log.send(WorkerEvent::Log(format!("{ts} [{lvl}] {msg}")));
                    PostMessageW(hwnd_num as HWND, WM_APP_EVENT, 0, 0);
                }),
                Box::new(move |_task, pct, msg| {
                    let _ = tx_prog.send(WorkerEvent::Progress(pct, msg.to_string()));
                    PostMessageW(hwnd_num as HWND, WM_APP_EVENT, 0, 0);
                }),
            );

            ShowWindow(hwnd, SW_SHOW);

            if let Some(sc) = opts.scenario.as_deref() {
                let mut sys = get_system_info(&state.logger);
                if sc == "winpe-ready" || sc == "no-windows-drive" {
                    sys.runtime_mode = RuntimeMode::WinPe;
                }
                state.system_info = Some(sys);
                state.apply_preview_scenario(sc);
            } else {
                state.spawn_task(|tx, logger| {
                    let sys = get_system_info(&logger);
                    let is_winpe = sys.is_winpe;
                    let uname = sys.username.clone();
                    let _ = tx.send(WorkerEvent::SystemLoaded(sys));
                    let parts = discover_windows_partitions(false);
                    let drives = list_storage_drives();
                    let _ = tx.send(WorkerEvent::DrivesLoaded(parts, drives));
                    if !is_winpe {
                        if let Ok(snap) = list_driver_snapshot(&logger) {
                            let _ = tx.send(WorkerEvent::DriversLoaded(snap));
                        }
                        if let Some(profile) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
                            let cands = scan_app_data_presets(&profile);
                            let part =
                                std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
                            let info = format!(
                                "Đã quét sẵn dữ liệu ứng dụng từ {} (loại trừ Chrome, Edge và phiên đăng nhập).",
                                profile.display()
                            );
                            let _ = tx.send(WorkerEvent::AppDataCandidatesLoaded(
                                cands, uname, part, info,
                            ));
                        }
                    }
                });
            }

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                if IsDialogMessageW(hwnd, &msg) == 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }

            CoUninitialize();
            msg.wParam as i32
        }
    }
}
