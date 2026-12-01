use super::*;

use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::UI::Controls as ctl;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetActiveWindow;

pub struct VaultSetupSelection {
    pub wifi_profiles: Vec<WifiProfileCandidate>,
    pub ssh_files: Vec<SshFileCandidate>,
    pub password: Zeroizing<String>,
}

const COL_MODAL_ERR: u32 = 0x001C_1CB9;
const COL_MODAL_ACCENT: u32 = 0x009E_5A0F;

const IDC_MODAL_WIFI_ALL: i32 = 9001;
const IDC_MODAL_WIFI_CLR: i32 = 9002;
const IDC_MODAL_SSH_CLR: i32 = 9003;

const IDC_MODAL_INFO: i32 = 9100;
const IDC_MODAL_WIFI_LBL: i32 = 9101;
const IDC_MODAL_LV_WIFI: i32 = 9102;
const IDC_MODAL_SSH_LBL: i32 = 9103;
const IDC_MODAL_LV_SSH: i32 = 9104;
const IDC_MODAL_P1_LBL: i32 = 9105;
const IDC_MODAL_PW1: i32 = 9106;
const IDC_MODAL_P2_LBL: i32 = 9107;
const IDC_MODAL_PW2: i32 = 9108;
const IDC_MODAL_LIVE_CNT: i32 = 9109;
const IDC_MODAL_ERR_LBL: i32 = 9110;

const IDC_MODAL_CFM_TITLE: i32 = 9120;
const IDC_MODAL_CFM_COUNT: i32 = 9121;
const IDC_MODAL_CFM_NOTE: i32 = 9122;
const IDC_MODAL_TOGGLE_LIST: i32 = 9123;
const IDC_MODAL_CFM_LIST: i32 = 9124;
const IDC_MODAL_SAVE_RETURN: i32 = 9125;
const IDC_MODAL_BACK_EDIT: i32 = 9126;
const IDC_MODAL_CFM_CANCEL: i32 = 9127;

const DM_SETDEFID_U: u32 = 0x0401;
const EN_CHANGE_U: u32 = 0x0300;
const VK_ESCAPE_U: usize = 0x1B;
const ES_MULTILINE_U: u32 = 0x0004;
const ES_AUTOVSCROLL_U: u32 = 0x0040;
const ES_READONLY_U: u32 = 0x0800;

struct ModalVaultState {
    owner: HWND,
    dlg: HWND,
    pw_only: bool,
    step: u8,
    cfm_list_expanded: bool,
    dpi: i32,
    f_body: HFONT,
    f_bold: HFONT,
    bg_brush: HBRUSH,

    // Step 1 controls
    lbl_info: HWND,
    lbl_wifi: HWND,
    btn_w_all: HWND,
    btn_w_clr: HWND,
    lv_wifi: HWND,
    lbl_ssh: HWND,
    btn_s_clr: HWND,
    lv_ssh: HWND,
    lbl_live_cnt: HWND,
    lbl_p1: HWND,
    pw1: HWND,
    lbl_p2: HWND,
    pw2: HWND,
    lbl_err: HWND,
    btn_ok: HWND,
    btn_cancel: HWND,

    // Step 2 inline confirmation controls
    lbl_cfm_title: HWND,
    lbl_cfm_count: HWND,
    lbl_cfm_note: HWND,
    btn_toggle_list: HWND,
    edit_cfm_list: HWND,
    btn_save_return: HWND,
    btn_back_edit: HWND,
    btn_cfm_cancel: HWND,

    wifi_all: Vec<WifiProfileCandidate>,
    ssh_all: Vec<SshFileCandidate>,
    picked_wifi: Vec<WifiProfileCandidate>,
    picked_ssh: Vec<SshFileCandidate>,
    password: Zeroizing<String>,
    done: bool,
    accepted: bool,
}

impl ModalVaultState {
    fn s(&self, v: i32) -> i32 {
        (v * self.dpi + 48) / 96
    }

    unsafe fn set_inline_err(&self, msg: &str) {
        if !self.lbl_err.is_null() {
            set_text(self.lbl_err, msg);
            InvalidateRect(self.lbl_err, std::ptr::null(), 1);
        }
    }

    unsafe fn update_live_summary_controls(&self) {
        if self.pw_only || self.lbl_live_cnt.is_null() {
            return;
        }
        let mut wifi_cnt = 0usize;
        for i in 0..self.wifi_all.len() {
            if lv_is_checked(self.lv_wifi, i as i32) {
                wifi_cnt += 1;
            }
        }
        let mut ssh_cnt = 0usize;
        for i in 0..self.ssh_all.len() {
            if lv_is_checked(self.lv_ssh, i as i32) {
                ssh_cnt += 1;
            }
        }
        let msg = format!("Đã chọn {} hồ sơ Wi-Fi và {} tệp SSH", wifi_cnt, ssh_cnt);
        set_text(self.lbl_live_cnt, &msg);
        InvalidateRect(self.lbl_live_cnt, std::ptr::null(), 1);
    }

    unsafe fn show_controls(&self, step: u8) {
        use windows_sys::Win32::UI::WindowsAndMessaging as wm;
        let s1 = if step == 1 { wm::SW_SHOW } else { wm::SW_HIDE };
        let s2 = if step == 2 { wm::SW_SHOW } else { wm::SW_HIDE };
        for h in [
            self.lbl_info,
            self.lbl_wifi,
            self.btn_w_all,
            self.btn_w_clr,
            self.lv_wifi,
            self.lbl_ssh,
            self.btn_s_clr,
            self.lv_ssh,
            self.lbl_live_cnt,
            self.lbl_p1,
            self.pw1,
            self.lbl_p2,
            self.pw2,
            self.lbl_err,
            self.btn_ok,
            self.btn_cancel,
        ] {
            if !h.is_null() {
                wm::ShowWindow(h, s1);
            }
        }
        for h in [
            self.lbl_cfm_title,
            self.lbl_cfm_count,
            self.lbl_cfm_note,
            self.btn_toggle_list,
            self.btn_save_return,
            self.btn_back_edit,
            self.btn_cfm_cancel,
        ] {
            if !h.is_null() {
                wm::ShowWindow(h, s2);
            }
        }
        if !self.edit_cfm_list.is_null() {
            let show_list = if step == 2 && self.cfm_list_expanded {
                wm::SW_SHOW
            } else {
                wm::SW_HIDE
            };
            wm::ShowWindow(self.edit_cfm_list, show_list);
        }
    }

    unsafe fn layout_setup_controls(&self) {
        use windows_sys::Win32::UI::WindowsAndMessaging as wm;
        if self.pw_only || self.dlg.is_null() {
            return;
        }
        let mut cr: RECT = std::mem::zeroed();
        wm::GetClientRect(self.dlg, &mut cr);
        let cw_full = (cr.right - cr.left).max(400);
        let ch = (cr.bottom - cr.top).max(360);
        let m = self.s(12).min(16);
        let cw = (cw_full - 2 * m).max(320);

        let (_, line_h) = measure_text_px(self.dlg, self.f_body, "Ág");
        let btn_sm_h = (line_h + 10).clamp(24, self.s(28));
        let btn_lg_h = (line_h + 14).clamp(28, self.s(34));
        let edit_h = (line_h + 10).clamp(24, self.s(28));

        if self.step == 1 {
            let mut cy = m;
            let info_txt = get_text(self.lbl_info);
            let info_h = measure_wrapped_h(self.dlg, self.f_body, &info_txt, cw);
            MoveWindow(self.lbl_info, m, cy, cw, info_h, 1);
            cy += info_h + 4;

            let (w_all_tw, _) = measure_text_px(self.dlg, self.f_body, "Chọn hết Wi-Fi");
            let (w_clr_tw, _) = measure_text_px(self.dlg, self.f_body, "Bỏ hết Wi-Fi");
            let w_all_w = (w_all_tw + 20).clamp(90, cw / 3);
            let w_clr_w = (w_clr_tw + 20).clamp(84, cw / 3);
            let lbl_w_w = (cw - w_all_w - w_clr_w - 14).max(120);
            MoveWindow(
                self.lbl_wifi,
                m,
                cy + (btn_sm_h - line_h) / 2,
                lbl_w_w,
                line_h + 2,
                1,
            );
            MoveWindow(
                self.btn_w_all,
                m + cw - w_all_w - w_clr_w - 6,
                cy,
                w_all_w,
                btn_sm_h,
                1,
            );
            MoveWindow(self.btn_w_clr, m + cw - w_clr_w, cy, w_clr_w, btn_sm_h, 1);
            cy += btn_sm_h + 4;

            // Compute fixed footer block height before splitting remaining height across ListViews
            let (s_clr_tw, _) = measure_text_px(self.dlg, self.f_body, "Bỏ chọn SSH");
            let s_clr_w = (s_clr_tw + 20).clamp(90, cw / 3);
            let ssh_hdr_h = btn_sm_h + 4;
            let live_h = line_h + 4;
            let err_h = line_h + 4;
            let pw_block_h = edit_h * 2 + 10;
            let footer_h = btn_lg_h + m;
            let reserved_below_wifi =
                6 + ssh_hdr_h + 6 + live_h + 4 + pw_block_h + 4 + err_h + 6 + footer_h;
            let avail_lists = (ch - cy - reserved_below_wifi).max(130);
            let wifi_h = (avail_lists * 52 / 100).max(65);
            let ssh_h = (avail_lists - wifi_h).max(65);

            MoveWindow(self.lv_wifi, m, cy, cw, wifi_h, 1);
            cy += wifi_h + 6;

            let lbl_s_w = (cw - s_clr_w - 8).max(120);
            MoveWindow(
                self.lbl_ssh,
                m,
                cy + (btn_sm_h - line_h) / 2,
                lbl_s_w,
                line_h + 2,
                1,
            );
            MoveWindow(self.btn_s_clr, m + cw - s_clr_w, cy, s_clr_w, btn_sm_h, 1);
            cy += btn_sm_h + 4;

            MoveWindow(self.lv_ssh, m, cy, cw, ssh_h, 1);
            cy += ssh_h + 6;

            MoveWindow(self.lbl_live_cnt, m, cy, cw, live_h, 1);
            cy += live_h + 4;

            let (p1_tw, _) = measure_text_px(self.dlg, self.f_bold, "Mật khẩu mã hóa:");
            let (p2_tw, _) = measure_text_px(self.dlg, self.f_bold, "Nhập lại mật khẩu:");
            let lbl_pw_w = p1_tw.max(p2_tw).clamp(110, cw * 45 / 100) + 10;
            let edit_w = (cw - lbl_pw_w - 8).max(120);

            MoveWindow(
                self.lbl_p1,
                m,
                cy + (edit_h - line_h) / 2,
                lbl_pw_w,
                line_h + 2,
                1,
            );
            MoveWindow(self.pw1, m + lbl_pw_w + 8, cy, edit_w, edit_h, 1);
            cy += edit_h + 6;

            MoveWindow(
                self.lbl_p2,
                m,
                cy + (edit_h - line_h) / 2,
                lbl_pw_w,
                line_h + 2,
                1,
            );
            MoveWindow(self.pw2, m + lbl_pw_w + 8, cy, edit_w, edit_h, 1);
            cy += edit_h + 4;

            MoveWindow(self.lbl_err, m, cy, cw, err_h, 1);

            let fy = ch - m - btn_lg_h;
            let (ok_tw, _) = measure_text_px(self.dlg, self.f_bold, "Tiếp tục xác nhận");
            let (can_tw, _) = measure_text_px(self.dlg, self.f_body, "Hủy");
            let can_w = (can_tw + 26).max(76);
            let ok_w = (ok_tw + 28).clamp(130, cw - can_w - 10);
            MoveWindow(
                self.btn_ok,
                m + cw - can_w - 8 - ok_w,
                fy,
                ok_w,
                btn_lg_h,
                1,
            );
            MoveWindow(self.btn_cancel, m + cw - can_w, fy, can_w, btn_lg_h, 1);
        } else {
            let mut cy = m;
            let (_, bold_h) = measure_text_px(self.dlg, self.f_bold, "Ág");
            let hdr_h = bold_h + 6;
            MoveWindow(self.lbl_cfm_title, m, cy, cw, hdr_h, 1);
            cy += hdr_h + 8;

            MoveWindow(self.lbl_cfm_count, m, cy, cw, hdr_h, 1);
            cy += hdr_h + 8;

            let note_txt = get_text(self.lbl_cfm_note);
            let note_h = measure_wrapped_h(self.dlg, self.f_body, &note_txt, cw);
            MoveWindow(self.lbl_cfm_note, m, cy, cw, note_h, 1);
            cy += note_h + 10;

            let tog_txt = if self.cfm_list_expanded {
                "Ẩn danh sách (-)"
            } else {
                "Xem danh sách (+)"
            };
            let (tog_tw, _) = measure_text_px(self.dlg, self.f_body, tog_txt);
            let tog_w = (tog_tw + 28).clamp(130, cw);
            MoveWindow(self.btn_toggle_list, m, cy, tog_w, btn_sm_h, 1);
            cy += btn_sm_h + 8;

            let fy = ch - m - btn_lg_h;
            if self.cfm_list_expanded {
                let list_h = (fy - cy - 10).max(80);
                MoveWindow(self.edit_cfm_list, m, cy, cw, list_h, 1);
            }

            let (sav_tw, _) = measure_text_px(self.dlg, self.f_bold, "Lưu và quay lại");
            let (bak_tw, _) = measure_text_px(self.dlg, self.f_body, "Quay lại sửa");
            let (can_tw, _) = measure_text_px(self.dlg, self.f_body, "Hủy");
            let can_w = (can_tw + 26).max(74);
            let bak_w = (bak_tw + 26).max(110);
            let sav_w = (sav_tw + 28).max(130);
            let total = sav_w + bak_w + can_w + 16;
            let (sav_w, bak_w, can_w) = if total > cw {
                let avail = (cw - 16).max(200);
                (
                    avail * 42 / 100,
                    avail * 34 / 100,
                    avail - avail * 42 / 100 - avail * 34 / 100,
                )
            } else {
                (sav_w, bak_w, can_w)
            };
            MoveWindow(
                self.btn_save_return,
                m + cw - can_w - bak_w - sav_w - 16,
                fy,
                sav_w,
                btn_lg_h,
                1,
            );
            MoveWindow(
                self.btn_back_edit,
                m + cw - can_w - bak_w - 8,
                fy,
                bak_w,
                btn_lg_h,
                1,
            );
            MoveWindow(self.btn_cfm_cancel, m + cw - can_w, fy, can_w, btn_lg_h, 1);
        }
    }

    unsafe fn set_step(&mut self, step: u8) {
        self.step = step;
        if step == 2 {
            self.cfm_list_expanded = false;
            set_text(self.btn_toggle_list, "Xem danh sách (+)");
            let cnt_line = format!(
                "Đã chọn {} hồ sơ Wi-Fi và {} tệp SSH",
                self.picked_wifi.len(),
                self.picked_ssh.len()
            );
            set_text(self.lbl_cfm_count, &cnt_line);

            let priv_cnt = self.picked_ssh.iter().filter(|s| s.is_private_key).count();
            let mut note = String::from(
                "Gói mã hóa dùng Argon2id + AES-256-GCM, không phụ thuộc DPAPI máy cũ.\r\nMật khẩu và nội dung hồ sơ không được ghi vào log hay manifest thường.",
            );
            if priv_cnt > 0 {
                note.push_str(&format!(
                    "\r\nLưu ý: đã chọn {priv_cnt} tệp khóa riêng SSH nhạy cảm."
                ));
            }
            set_text(self.lbl_cfm_note, &note);

            let mut detail = String::new();
            if !self.picked_wifi.is_empty() {
                detail.push_str(&format!(
                    "Hồ sơ Wi-Fi đã chọn ({}):\r\n",
                    self.picked_wifi.len()
                ));
                for (idx, w) in self.picked_wifi.iter().enumerate() {
                    detail.push_str(&format!(
                        "  {}. {} [{}]\r\n",
                        idx + 1,
                        w.profile_name,
                        w.interface_name
                    ));
                }
                detail.push_str("\r\n");
            }
            if !self.picked_ssh.is_empty() {
                detail.push_str(&format!("Tệp SSH đã chọn ({}):\r\n", self.picked_ssh.len()));
                for (idx, s) in self.picked_ssh.iter().enumerate() {
                    let tag = if s.is_private_key {
                        " [KHÓA RIÊNG]"
                    } else {
                        ""
                    };
                    detail.push_str(&format!(
                        "  {}. {}{} ({})\r\n",
                        idx + 1,
                        s.file_name,
                        tag,
                        format_human_bytes(s.size_bytes)
                    ));
                }
            }
            set_text(self.edit_cfm_list, detail.trim_end());
        }
        self.show_controls(step);
        self.layout_setup_controls();
        InvalidateRect(self.dlg, std::ptr::null(), 1);
        if step == 1 {
            SendMessageW(self.dlg, DM_SETDEFID_U, wm_idok_usize(), 0);
            SetFocus(self.pw1);
        } else {
            SendMessageW(self.dlg, DM_SETDEFID_U, IDC_MODAL_SAVE_RETURN as usize, 0);
            SetFocus(self.btn_save_return);
        }
    }

    unsafe fn validate_and_advance_step(&mut self) {
        let p1 = Zeroizing::new(get_text(self.pw1));
        if p1.is_empty() {
            self.set_inline_err("Vui lòng nhập mật khẩu mã hóa (không để trống).");
            SetFocus(self.pw1);
            return;
        }
        let p2 = Zeroizing::new(get_text(self.pw2));
        if *p1 != *p2 {
            self.set_inline_err("Hai lần nhập mật khẩu chưa khớp.");
            SetFocus(self.pw2);
            return;
        }
        let mut sel_wifi = Vec::new();
        for (idx, w) in self.wifi_all.iter().enumerate() {
            if lv_is_checked(self.lv_wifi, idx as i32) {
                sel_wifi.push(w.clone());
            }
        }
        let mut sel_ssh = Vec::new();
        for (idx, s) in self.ssh_all.iter().enumerate() {
            if lv_is_checked(self.lv_ssh, idx as i32) {
                sel_ssh.push(s.clone());
            }
        }
        if sel_wifi.is_empty() && sel_ssh.is_empty() {
            self.set_inline_err("Hãy tích ít nhất 1 hồ sơ Wi-Fi hoặc tệp .ssh trước khi tiếp tục.");
            SetFocus(self.lv_wifi);
            return;
        }
        self.set_inline_err("");
        self.picked_wifi = sel_wifi;
        self.picked_ssh = sel_ssh;
        self.password = p1;
        self.set_step(2);
    }

    unsafe fn accept_and_close(&mut self) {
        use windows_sys::Win32::UI::WindowsAndMessaging as wm;
        self.accepted = true;
        self.done = true;
        wm::PostMessageW(self.dlg, wm::WM_NULL, 0, 0);
    }

    unsafe fn cancel_and_close(&mut self) {
        use windows_sys::Win32::UI::WindowsAndMessaging as wm;
        self.picked_wifi.clear();
        self.picked_ssh.clear();
        self.password = Zeroizing::new(String::new());
        self.accepted = false;
        self.done = true;
        wm::PostMessageW(self.dlg, wm::WM_NULL, 0, 0);
    }
}

fn wm_idok_usize() -> usize {
    windows_sys::Win32::UI::WindowsAndMessaging::IDOK as usize
}

unsafe fn clamp_modal_rect(
    owner: HWND,
    desired_w: i32,
    desired_h: i32,
    min_w: i32,
    min_h: i32,
) -> (i32, i32, i32, i32) {
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;
    let mut mi: MONITORINFO = std::mem::zeroed();
    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    let hmon = MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST);
    let work_rc = if !hmon.is_null() && GetMonitorInfoW(hmon, &mut mi) != 0 {
        mi.rcWork
    } else {
        RECT {
            left: 0,
            top: 0,
            right: wm::GetSystemMetrics(wm::SM_CXSCREEN),
            bottom: wm::GetSystemMetrics(wm::SM_CYSCREEN),
        }
    };
    let mw = (work_rc.right - work_rc.left).max(420);
    let mh = (work_rc.bottom - work_rc.top).max(360);

    let mut owner_rc: RECT = std::mem::zeroed();
    wm::GetWindowRect(owner, &mut owner_rc);
    let ow = (owner_rc.right - owner_rc.left).max(420);
    let oh = (owner_rc.bottom - owner_rc.top).max(360);

    let max_w = (mw - 16).min((ow - 16).max(min_w));
    let max_h = (mh - 16).min((oh - 16).max(min_h));
    let w = desired_w.clamp(min_w.min(max_w), max_w);
    let h = desired_h.clamp(min_h.min(max_h), max_h);

    let min_x = work_rc.left + 4;
    let max_x = (work_rc.right - w - 4).max(min_x);
    let min_y = work_rc.top + 4;
    let max_y = (work_rc.bottom - h - 4).max(min_y);
    let x = (owner_rc.left + ((ow - w) / 2)).clamp(min_x, max_x);
    let y = (owner_rc.top + ((oh - h) / 2)).clamp(min_y, max_y);
    (x, y, w, h)
}

unsafe fn ensure_modal_class() -> Vec<u16> {
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;
    static ONCE: std::sync::Once = std::sync::Once::new();
    let cls = to_wide_null("FastRestoreModalDlg");
    ONCE.call_once(|| {
        let hinst = GetModuleHandleW(std::ptr::null());
        let wc = wm::WNDCLASSEXW {
            cbSize: std::mem::size_of::<wm::WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(modal_vault_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: std::ptr::null_mut(),
            hCursor: wm::LoadCursorW(std::ptr::null_mut(), wm::IDC_ARROW),
            hbrBackground: CreateSolidBrush(COL_BG_WINDOW),
            lpszMenuName: std::ptr::null(),
            lpszClassName: cls.as_ptr(),
            hIconSm: std::ptr::null_mut(),
        };
        wm::RegisterClassExW(&wc);
    });
    cls
}

unsafe extern "system" fn modal_vault_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;
    let ptr = wm::GetWindowLongPtrW(hwnd, wm::GWLP_USERDATA) as *mut ModalVaultState;
    match msg {
        wm::WM_CREATE => {
            let cs = &*(lparam as *const wm::CREATESTRUCTW);
            wm::SetWindowLongPtrW(hwnd, wm::GWLP_USERDATA, cs.lpCreateParams as isize);
            0
        }
        wm::WM_CTLCOLORSTATIC => {
            if !ptr.is_null() {
                let st = &*ptr;
                SetBkColor(wparam as _, COL_BG_WINDOW);
                let ctrl = lparam as HWND;
                let color = if !st.lbl_err.is_null() && ctrl == st.lbl_err {
                    COL_MODAL_ERR
                } else if !st.lbl_cfm_count.is_null() && ctrl == st.lbl_cfm_count {
                    COL_MODAL_ACCENT
                } else {
                    COL_INK
                };
                SetTextColor(wparam as _, color);
                return st.bg_brush as LRESULT;
            }
            wm::DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        wm::WM_NOTIFY => {
            if !ptr.is_null() {
                let st = &*ptr;
                if !st.pw_only && lparam != 0 {
                    let hdr = &*(lparam as *const ctl::NMHDR);
                    if hdr.code == ctl::LVN_ITEMCHANGED
                        && (hdr.hwndFrom == st.lv_wifi || hdr.hwndFrom == st.lv_ssh)
                    {
                        let nmlv = &*(lparam as *const ctl::NMLISTVIEW);
                        if (nmlv.uChanged & ctl::LVIF_STATE) != 0
                            && (((nmlv.uNewState ^ nmlv.uOldState) & 0xF000) != 0)
                        {
                            st.update_live_summary_controls();
                            st.set_inline_err("");
                        }
                    }
                }
            }
            0
        }
        wm::WM_KEYDOWN => {
            if !ptr.is_null() && wparam == VK_ESCAPE_U {
                let st = &mut *ptr;
                st.cancel_and_close();
                return 0;
            }
            wm::DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        wm::WM_COMMAND => {
            if ptr.is_null() {
                return 0;
            }
            let st = &mut *ptr;
            let id = (wparam & 0xFFFF) as i32;
            let code = ((wparam >> 16) & 0xFFFF) as u32;
            match id {
                IDC_MODAL_PW1 | IDC_MODAL_PW2 if code == EN_CHANGE_U => {
                    st.set_inline_err("");
                }
                IDC_MODAL_WIFI_ALL => {
                    for i in 0..st.wifi_all.len() {
                        lv_set_checked(st.lv_wifi, i as i32, true);
                    }
                    st.update_live_summary_controls();
                    st.set_inline_err("");
                }
                IDC_MODAL_WIFI_CLR => {
                    for i in 0..st.wifi_all.len() {
                        lv_set_checked(st.lv_wifi, i as i32, false);
                    }
                    st.update_live_summary_controls();
                    st.set_inline_err("");
                }
                IDC_MODAL_SSH_CLR => {
                    for i in 0..st.ssh_all.len() {
                        lv_set_checked(st.lv_ssh, i as i32, false);
                    }
                    st.update_live_summary_controls();
                    st.set_inline_err("");
                }
                IDC_MODAL_TOGGLE_LIST if st.step == 2 => {
                    st.cfm_list_expanded = !st.cfm_list_expanded;
                    let txt = if st.cfm_list_expanded {
                        "Ẩn danh sách (-)"
                    } else {
                        "Xem danh sách (+)"
                    };
                    set_text(st.btn_toggle_list, txt);
                    st.show_controls(2);
                    st.layout_setup_controls();
                    InvalidateRect(hwnd, std::ptr::null(), 1);
                }
                IDC_MODAL_BACK_EDIT if st.step == 2 => {
                    st.set_step(1);
                }
                IDC_MODAL_SAVE_RETURN if st.step == 2 => {
                    st.accept_and_close();
                }
                wm::IDOK => {
                    if st.pw_only {
                        let p1 = Zeroizing::new(get_text(st.pw1));
                        if p1.is_empty() {
                            msg_err(
                                hwnd,
                                "FastRestore",
                                "Vui lòng nhập mật khẩu (không để trống).",
                            );
                            SetFocus(st.pw1);
                            return 0;
                        }
                        st.password = p1;
                        st.accept_and_close();
                        return 0;
                    }
                    if st.step == 1 {
                        st.validate_and_advance_step();
                    } else {
                        st.accept_and_close();
                    }
                }
                wm::IDCANCEL | IDC_MODAL_CFM_CANCEL => {
                    st.cancel_and_close();
                }
                _ => {}
            }
            0
        }
        wm::WM_CLOSE => {
            if !ptr.is_null() {
                let st = &mut *ptr;
                st.cancel_and_close();
            }
            0
        }
        _ => wm::DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn run_modal_vault_loop(st: &mut ModalVaultState) {
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;
    EnableWindow(st.owner, 0);
    wm::ShowWindow(st.dlg, wm::SW_SHOW);
    let mut msg: wm::MSG = std::mem::zeroed();
    while !st.done && wm::GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
        if msg.message == wm::WM_KEYDOWN && msg.wParam == VK_ESCAPE_U {
            st.cancel_and_close();
            continue;
        }
        if wm::IsDialogMessageW(st.dlg, &msg) == 0 {
            wm::TranslateMessage(&msg);
            wm::DispatchMessageW(&msg);
        }
    }
    let empty = to_wide_null("");
    if !st.pw1.is_null() {
        wm::SetWindowTextW(st.pw1, empty.as_ptr());
    }
    if !st.pw2.is_null() {
        wm::SetWindowTextW(st.pw2, empty.as_ptr());
    }
    if !st.edit_cfm_list.is_null() {
        wm::SetWindowTextW(st.edit_cfm_list, empty.as_ptr());
    }
    // Re-enable owner and transfer activation BEFORE hiding/destroying popup so Windows
    // always returns interaction and focus directly to the main FastRestore window.
    EnableWindow(st.owner, 1);
    wm::ShowWindow(st.dlg, wm::SW_HIDE);
    wm::SetForegroundWindow(st.owner);
    SetActiveWindow(st.owner);
    wm::SetWindowLongPtrW(st.dlg, wm::GWLP_USERDATA, 0);
    wm::DestroyWindow(st.dlg);
    if !st.bg_brush.is_null() {
        DeleteObject(st.bg_brush as _);
    }
}

pub unsafe fn prompt_vault_setup_dialog(
    owner: HWND,
    initial_wifi: &[WifiProfileCandidate],
    initial_ssh: &[SshFileCandidate],
    wifi_override: Option<&[WifiProfileCandidate]>,
    ssh_override: Option<&[SshFileCandidate]>,
) -> Option<VaultSetupSelection> {
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;
    let wifi_all = match wifi_override {
        Some(items) => items.to_vec(),
        None => list_wifi_profiles(),
    };
    let ssh_all = match ssh_override {
        Some(items) => items.to_vec(),
        None => {
            let ssh_dir = std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join(".ssh"));
            ssh_dir
                .as_deref()
                .map(list_ssh_candidates)
                .unwrap_or_default()
        }
    };

    let dpi = (GetDpiForWindow(owner) as i32).max(96);
    let s = |v: i32| (v * dpi + 48) / 96;
    let f_body = create_ui_font(dpi, 10, 400);
    let f_bold = create_ui_font(dpi, 10, 600);

    let (x, y, w, h) = clamp_modal_rect(owner, s(680), s(580), 540, 480);

    let cls = ensure_modal_class();
    let title_w = to_wide_null("Cấu hình gói mã hóa Wi-Fi & SSH");
    let mut st = Box::new(ModalVaultState {
        owner,
        dlg: std::ptr::null_mut(),
        pw_only: false,
        step: 1,
        cfm_list_expanded: false,
        dpi,
        f_body,
        f_bold,
        bg_brush: CreateSolidBrush(COL_BG_WINDOW),
        lbl_info: std::ptr::null_mut(),
        lbl_wifi: std::ptr::null_mut(),
        btn_w_all: std::ptr::null_mut(),
        btn_w_clr: std::ptr::null_mut(),
        lv_wifi: std::ptr::null_mut(),
        lbl_ssh: std::ptr::null_mut(),
        btn_s_clr: std::ptr::null_mut(),
        lv_ssh: std::ptr::null_mut(),
        lbl_live_cnt: std::ptr::null_mut(),
        lbl_p1: std::ptr::null_mut(),
        pw1: std::ptr::null_mut(),
        lbl_p2: std::ptr::null_mut(),
        pw2: std::ptr::null_mut(),
        lbl_err: std::ptr::null_mut(),
        btn_ok: std::ptr::null_mut(),
        btn_cancel: std::ptr::null_mut(),
        lbl_cfm_title: std::ptr::null_mut(),
        lbl_cfm_count: std::ptr::null_mut(),
        lbl_cfm_note: std::ptr::null_mut(),
        btn_toggle_list: std::ptr::null_mut(),
        edit_cfm_list: std::ptr::null_mut(),
        btn_save_return: std::ptr::null_mut(),
        btn_back_edit: std::ptr::null_mut(),
        btn_cfm_cancel: std::ptr::null_mut(),
        wifi_all,
        ssh_all,
        picked_wifi: Vec::new(),
        picked_ssh: Vec::new(),
        password: Zeroizing::new(String::new()),
        done: false,
        accepted: false,
    });
    let raw: *mut ModalVaultState = &mut *st;
    let dlg = wm::CreateWindowExW(
        0,
        cls.as_ptr(),
        title_w.as_ptr(),
        wm::WS_OVERLAPPED | wm::WS_CAPTION | wm::WS_SYSMENU,
        x,
        y,
        w,
        h,
        owner,
        std::ptr::null_mut(),
        GetModuleHandleW(std::ptr::null()),
        raw.cast(),
    );
    st.dlg = dlg;

    let mut cr: RECT = std::mem::zeroed();
    wm::GetClientRect(dlg, &mut cr);
    let m = s(12).min(16);
    let cw = (cr.right - cr.left - 2 * m).max(320);
    let sb = (22 * dpi + 48) / 96;
    let lv_avail = (cw - sb).max(200);

    // Step 1 controls
    st.lbl_info = create_ctrl(
        "STATIC",
        "Mặc định BỎ CHỌN tất cả. Tích từng mạng Wi-Fi hoặc tệp .ssh cần mang theo (mở lại bằng mật khẩu trên Windows mới / WinPE).",
        0u32,
        0,
        dlg,
        IDC_MODAL_INFO,
        f_body,
    );
    st.lbl_wifi = create_ctrl(
        "STATIC",
        "1. Hồ sơ Wi-Fi trên máy:",
        0u32,
        0,
        dlg,
        IDC_MODAL_WIFI_LBL,
        f_bold,
    );
    st.btn_w_all = create_ctrl(
        "BUTTON",
        "Chọn hết Wi-Fi",
        wm::BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        dlg,
        IDC_MODAL_WIFI_ALL,
        f_body,
    );
    st.btn_w_clr = create_ctrl(
        "BUTTON",
        "Bỏ hết Wi-Fi",
        wm::BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        dlg,
        IDC_MODAL_WIFI_CLR,
        f_body,
    );

    st.lv_wifi = create_listview(dlg, IDC_MODAL_LV_WIFI, true, f_body);
    let wc0 = lv_avail * 60 / 100;
    lv_add_col(st.lv_wifi, 0, "Tên hồ sơ Wi-Fi (SSID)", wc0);
    lv_add_col(st.lv_wifi, 1, "Adapter / Giao diện", lv_avail - wc0);
    for (i, witem) in st.wifi_all.iter().enumerate() {
        let chk = initial_wifi.iter().any(|x| {
            x.profile_name == witem.profile_name && x.interface_name == witem.interface_name
        });
        lv_insert_row(
            st.lv_wifi,
            i as i32,
            &[&witem.profile_name, &witem.interface_name],
            Some(chk),
        );
    }

    st.lbl_ssh = create_ctrl(
        "STATIC",
        "2. Tệp trong thư mục .ssh (khóa riêng được đánh dấu):",
        0u32,
        0,
        dlg,
        IDC_MODAL_SSH_LBL,
        f_bold,
    );
    st.btn_s_clr = create_ctrl(
        "BUTTON",
        "Bỏ chọn SSH",
        wm::BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        dlg,
        IDC_MODAL_SSH_CLR,
        f_body,
    );

    st.lv_ssh = create_listview(dlg, IDC_MODAL_LV_SSH, true, f_body);
    let sc0 = lv_avail * 42 / 100;
    let sc1 = lv_avail * 38 / 100;
    lv_add_col(st.lv_ssh, 0, "Tên tệp", sc0);
    lv_add_col(st.lv_ssh, 1, "Phân loại", sc1);
    lv_add_col(st.lv_ssh, 2, "Dung lượng", lv_avail - sc0 - sc1);
    for (i, sitem) in st.ssh_all.iter().enumerate() {
        let kind = if sitem.is_private_key {
            "KHÓA RIÊNG (nhạy cảm)"
        } else {
            "Config / Public / Known"
        };
        let sz = format_human_bytes(sitem.size_bytes);
        let chk = initial_ssh.iter().any(|x| x.rel_path == sitem.rel_path);
        lv_insert_row(
            st.lv_ssh,
            i as i32,
            &[&sitem.file_name, kind, &sz],
            Some(chk),
        );
    }

    st.lbl_live_cnt = create_ctrl(
        "STATIC",
        "Đã chọn 0 hồ sơ Wi-Fi và 0 tệp SSH",
        0u32,
        0,
        dlg,
        IDC_MODAL_LIVE_CNT,
        f_bold,
    );
    st.lbl_p1 = create_ctrl(
        "STATIC",
        "Mật khẩu mã hóa:",
        0u32,
        0,
        dlg,
        IDC_MODAL_P1_LBL,
        f_bold,
    );
    st.pw1 = create_ctrl(
        "EDIT",
        "",
        (ES_AUTOHSCROLL as u32) | ES_PASSWORD_U | WS_BORDER | WS_TABSTOP,
        0,
        dlg,
        IDC_MODAL_PW1,
        f_body,
    );
    st.lbl_p2 = create_ctrl(
        "STATIC",
        "Nhập lại mật khẩu:",
        0u32,
        0,
        dlg,
        IDC_MODAL_P2_LBL,
        f_bold,
    );
    st.pw2 = create_ctrl(
        "EDIT",
        "",
        (ES_AUTOHSCROLL as u32) | ES_PASSWORD_U | WS_BORDER | WS_TABSTOP,
        0,
        dlg,
        IDC_MODAL_PW2,
        f_body,
    );
    st.lbl_err = create_ctrl("STATIC", "", 0u32, 0, dlg, IDC_MODAL_ERR_LBL, f_bold);
    st.btn_ok = create_ctrl(
        "BUTTON",
        "Tiếp tục xác nhận",
        wm::BS_DEFPUSHBUTTON as u32 | WS_TABSTOP,
        0,
        dlg,
        wm::IDOK,
        f_bold,
    );
    st.btn_cancel = create_ctrl(
        "BUTTON",
        "Hủy",
        wm::BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        dlg,
        wm::IDCANCEL,
        f_body,
    );

    // Step 2 inline confirmation controls
    st.lbl_cfm_title = create_ctrl(
        "STATIC",
        "Xác nhận cấu hình gói mã hóa Wi-Fi & SSH",
        0u32,
        0,
        dlg,
        IDC_MODAL_CFM_TITLE,
        f_bold,
    );
    st.lbl_cfm_count = create_ctrl(
        "STATIC",
        "Đã chọn 0 hồ sơ Wi-Fi và 0 tệp SSH",
        0u32,
        0,
        dlg,
        IDC_MODAL_CFM_COUNT,
        f_bold,
    );
    st.lbl_cfm_note = create_ctrl("STATIC", "", 0u32, 0, dlg, IDC_MODAL_CFM_NOTE, f_body);
    st.btn_toggle_list = create_ctrl(
        "BUTTON",
        "Xem danh sách (+)",
        wm::BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        dlg,
        IDC_MODAL_TOGGLE_LIST,
        f_body,
    );
    st.edit_cfm_list = create_ctrl(
        "EDIT",
        "",
        ES_MULTILINE_U | ES_AUTOVSCROLL_U | ES_READONLY_U | WS_VSCROLL | WS_BORDER | WS_TABSTOP,
        0,
        dlg,
        IDC_MODAL_CFM_LIST,
        f_body,
    );
    st.btn_save_return = create_ctrl(
        "BUTTON",
        "Lưu và quay lại",
        wm::BS_DEFPUSHBUTTON as u32 | WS_TABSTOP,
        0,
        dlg,
        IDC_MODAL_SAVE_RETURN,
        f_bold,
    );
    st.btn_back_edit = create_ctrl(
        "BUTTON",
        "Quay lại sửa",
        wm::BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        dlg,
        IDC_MODAL_BACK_EDIT,
        f_body,
    );
    st.btn_cfm_cancel = create_ctrl(
        "BUTTON",
        "Hủy",
        wm::BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        dlg,
        IDC_MODAL_CFM_CANCEL,
        f_body,
    );

    st.update_live_summary_controls();
    st.show_controls(1);
    st.layout_setup_controls();

    SetFocus(st.pw1);
    run_modal_vault_loop(&mut st);
    DeleteObject(f_body as _);
    DeleteObject(f_bold as _);

    if st.accepted {
        Some(VaultSetupSelection {
            wifi_profiles: std::mem::take(&mut st.picked_wifi),
            ssh_files: std::mem::take(&mut st.picked_ssh),
            password: std::mem::replace(&mut st.password, Zeroizing::new(String::new())),
        })
    } else {
        None
    }
}

pub unsafe fn prompt_password_dialog(
    owner: HWND,
    title: &str,
    subtitle: &str,
) -> Option<Zeroizing<String>> {
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;
    let dpi = (GetDpiForWindow(owner) as i32).max(96);
    let s = |v: i32| (v * dpi + 48) / 96;
    let f_body = create_ui_font(dpi, 10, 400);
    let f_bold = create_ui_font(dpi, 10, 600);

    let (x, y, w, h) = clamp_modal_rect(owner, s(470), s(220), 380, 190);

    let cls = ensure_modal_class();
    let title_w = to_wide_null(title);
    let mut st = Box::new(ModalVaultState {
        owner,
        dlg: std::ptr::null_mut(),
        pw_only: true,
        step: 1,
        cfm_list_expanded: false,
        dpi,
        f_body,
        f_bold,
        bg_brush: CreateSolidBrush(COL_BG_WINDOW),
        lbl_info: std::ptr::null_mut(),
        lbl_wifi: std::ptr::null_mut(),
        btn_w_all: std::ptr::null_mut(),
        btn_w_clr: std::ptr::null_mut(),
        lv_wifi: std::ptr::null_mut(),
        lbl_ssh: std::ptr::null_mut(),
        btn_s_clr: std::ptr::null_mut(),
        lv_ssh: std::ptr::null_mut(),
        lbl_live_cnt: std::ptr::null_mut(),
        lbl_p1: std::ptr::null_mut(),
        pw1: std::ptr::null_mut(),
        lbl_p2: std::ptr::null_mut(),
        pw2: std::ptr::null_mut(),
        lbl_err: std::ptr::null_mut(),
        btn_ok: std::ptr::null_mut(),
        btn_cancel: std::ptr::null_mut(),
        lbl_cfm_title: std::ptr::null_mut(),
        lbl_cfm_count: std::ptr::null_mut(),
        lbl_cfm_note: std::ptr::null_mut(),
        btn_toggle_list: std::ptr::null_mut(),
        edit_cfm_list: std::ptr::null_mut(),
        btn_save_return: std::ptr::null_mut(),
        btn_back_edit: std::ptr::null_mut(),
        btn_cfm_cancel: std::ptr::null_mut(),
        wifi_all: Vec::new(),
        ssh_all: Vec::new(),
        picked_wifi: Vec::new(),
        picked_ssh: Vec::new(),
        password: Zeroizing::new(String::new()),
        done: false,
        accepted: false,
    });
    let raw: *mut ModalVaultState = &mut *st;
    let dlg = wm::CreateWindowExW(
        0,
        cls.as_ptr(),
        title_w.as_ptr(),
        wm::WS_OVERLAPPED | wm::WS_CAPTION | wm::WS_SYSMENU,
        x,
        y,
        w,
        h,
        owner,
        std::ptr::null_mut(),
        GetModuleHandleW(std::ptr::null()),
        raw.cast(),
    );
    st.dlg = dlg;

    let mut cr: RECT = std::mem::zeroed();
    wm::GetClientRect(dlg, &mut cr);
    let m = s(14);
    let cw = (cr.right - cr.left - m * 2).max(260);
    let ch = (cr.bottom - cr.top).max(150);
    let lbl = create_ctrl("STATIC", subtitle, 0u32, 0, dlg, 9200, f_body);
    let sub_h = measure_wrapped_h(dlg, f_body, subtitle, cw);
    MoveWindow(lbl, m, s(12), cw, sub_h, 1);

    let pw_y = (s(16) + sub_h).max(s(62));
    let lbl_pw = create_ctrl("STATIC", "Mật khẩu:", 0u32, 0, dlg, 9201, f_bold);
    MoveWindow(lbl_pw, m, pw_y + s(4), s(95), s(24), 1);
    st.pw1 = create_ctrl(
        "EDIT",
        "",
        (ES_AUTOHSCROLL as u32) | ES_PASSWORD_U | WS_BORDER | WS_TABSTOP,
        0,
        dlg,
        9202,
        f_body,
    );
    MoveWindow(st.pw1, m + s(102), pw_y, (cw - s(102)).max(120), s(28), 1);

    let fy = (ch - m - s(32)).max(pw_y + s(38));
    let ok_btn = create_ctrl(
        "BUTTON",
        "Mở khóa",
        wm::BS_DEFPUSHBUTTON as u32 | WS_TABSTOP,
        0,
        dlg,
        wm::IDOK,
        f_bold,
    );
    MoveWindow(ok_btn, m + cw - s(216), fy, s(110), s(32), 1);
    let cancel_btn = create_ctrl(
        "BUTTON",
        "Hủy",
        wm::BS_PUSHBUTTON as u32 | WS_TABSTOP,
        0,
        dlg,
        wm::IDCANCEL,
        f_body,
    );
    MoveWindow(cancel_btn, m + cw - s(96), fy, s(96), s(32), 1);

    SetFocus(st.pw1);
    run_modal_vault_loop(&mut st);
    DeleteObject(f_body as _);
    DeleteObject(f_bold as _);

    if st.accepted {
        Some(std::mem::replace(
            &mut st.password,
            Zeroizing::new(String::new()),
        ))
    } else {
        None
    }
}

pub unsafe fn open_vault_interactive_flow(
    owner: HWND,
    is_winpe: bool,
    default_vault_path: Option<&Path>,
    target_profile_dir: Option<&Path>,
    logger: &AppLogger,
) -> Option<String> {
    let vault_path: PathBuf = if let Some(p) = default_vault_path {
        p.to_path_buf()
    } else {
        let filter: Vec<u16> = "FastRestore Vault (*.frvault)\0*.frvault\0All (*.*)\0*.*\0\0"
            .encode_utf16()
            .collect();
        let picked = pick_open_file(owner, "Chọn gói mã hóa Wi-Fi & SSH (.frvault)", &filter)?;
        PathBuf::from(picked)
    };

    if !vault_path.exists() {
        msg_err(
            owner,
            "FastRestore",
            &format!("Không tìm thấy tệp gói mã hóa:\n{}", vault_path.display()),
        );
        return None;
    }

    let subtitle = format!(
        "Tệp: {}\nNhập mật khẩu để giải mã (không dùng DPAPI từ máy cũ).",
        vault_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(VAULT_DEFAULT_FILE_NAME)
    );

    let payload = loop {
        let pw = prompt_password_dialog(owner, "Mở gói mã hóa Wi-Fi & SSH", &subtitle)?;
        match load_and_decrypt_vault(&vault_path, &pw) {
            Ok(p) => break p,
            Err(e) => {
                if !msg_confirm(
                    owner,
                    "Giải mã thất bại",
                    &format!("{e}\n\nBạn có muốn nhập lại mật khẩu khác không?"),
                ) {
                    return None;
                }
            }
        }
    };

    let mut list_text = format!("Đã giải mã gói tạo lúc {}:\n\n", payload.created_at);
    if payload.wifi_profiles.is_empty() {
        list_text.push_str("- Hồ sơ Wi-Fi: 0\n");
    } else {
        list_text.push_str(&format!(
            "- Hồ sơ Wi-Fi ({}):\n",
            payload.wifi_profiles.len()
        ));
        for w in &payload.wifi_profiles {
            list_text.push_str(&format!("   * {} [{}]\n", w.profile_name, w.interface_name));
        }
    }
    if payload.ssh_files.is_empty() {
        list_text.push_str("- Tệp SSH: 0\n");
    } else {
        list_text.push_str(&format!("- Tệp SSH ({}):\n", payload.ssh_files.len()));
        for s in &payload.ssh_files {
            let tag = if s.is_private_key {
                " [KHÓA RIÊNG]"
            } else {
                ""
            };
            list_text.push_str(&format!("   * {}{}\n", s.rel_path, tag));
        }
    }
    if is_winpe {
        list_text.push_str(
            "\n(Đang ở WinPE: chỉ khôi phục tệp SSH vào hồ sơ Windows đích; hồ sơ Wi-Fi nạp sau khi boot vào Windows.)",
        );
    }
    msg_info(owner, "Nội dung gói mã hóa đã giải mã", &list_text);

    let target_profile = target_profile_dir
        .map(Path::to_path_buf)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from));
    let mut restore_ssh = false;
    let mut import_wifi = false;

    if !payload.ssh_files.is_empty() {
        if let Some(ref prof) = target_profile {
            restore_ssh = msg_confirm(
                owner,
                "Khôi phục tệp SSH",
                &format!(
                    "Khôi phục {} tệp SSH vào thư mục:\n{}\n(Tệp trùng tên sẽ được sao lưu thành .bak trước khi chép.)",
                    payload.ssh_files.len(),
                    prof.join(".ssh").display()
                ),
            );
        }
    }
    if !payload.wifi_profiles.is_empty() && !is_winpe {
        import_wifi = msg_confirm(
            owner,
            "Nạp hồ sơ Wi-Fi",
            &format!(
                "Nạp {} hồ sơ Wi-Fi vào Windows hiện tại qua netsh (tạo XML tạm hạn chế quyền và tự xóa sau khi nạp)?",
                payload.wifi_profiles.len()
            ),
        );
    }

    if !restore_ssh && !import_wifi {
        return Some(format!(
            "Đã mở & xác minh gói mã hóa ({} Wi-Fi, {} SSH; chưa ghi thay đổi lên máy).",
            payload.wifi_profiles.len(),
            payload.ssh_files.len()
        ));
    }

    let prof_ref = target_profile.unwrap_or_else(|| PathBuf::from("C:\\Users\\Default"));
    match restore_vault_payload_to_target(
        &payload,
        &prof_ref,
        restore_ssh,
        import_wifi,
        is_winpe,
        None,
        logger,
    ) {
        Ok(res) => {
            let mut msg = format!(
                "Hoàn tất mở gói mã hóa: khôi phục {}/{} SSH, nạp {}/{} Wi-Fi.",
                res.ssh_restored, res.ssh_total, res.wifi_imported, res.wifi_total
            );
            if !res.messages.is_empty() {
                msg.push_str("\n\nChi tiết:\n");
                msg.push_str(&res.messages.join("\n"));
            }
            msg_info(owner, "Khôi phục gói mã hóa", &msg);
            Some(format!(
                "Gói mã hóa: {}/{} SSH, {}/{} Wi-Fi.",
                res.ssh_restored, res.ssh_total, res.wifi_imported, res.wifi_total
            ))
        }
        Err(e) => {
            msg_err(owner, "Lỗi khôi phục gói mã hóa", &e);
            None
        }
    }
}

pub unsafe fn ensure_zalo_ready_or_abort(owner: HWND, cands: &[AppDataSourceCandidate]) -> bool {
    if !cands.iter().any(candidate_is_zalo_data) {
        return true;
    }
    loop {
        let pids = find_running_zalo_pids();
        if pids.is_empty() {
            return true;
        }
        let pid_str = pids
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let t = to_wide_null("Zalo đang chạy");
        let m = to_wide_null(&format!(
            "Phát hiện Zalo.exe đang chạy (PID: {pid_str}).\nVui lòng thoát hẳn Zalo (kể cả biểu tượng dưới khay hệ thống) rồi thử lại để tránh lỗi khóa/thiếu tệp dữ liệu.\n\n- YES: Tôi đã thoát Zalo — Kiểm tra lại\n- NO: Hỏi xác nhận riêng để dừng Zalo.exe\n- CANCEL: Hủy thao tác sao lưu"
        ));
        let ans = MessageBoxW(
            owner,
            m.as_ptr(),
            t.as_ptr(),
            MB_YESNOCANCEL | MB_ICONWARNING,
        );
        if ans == IDYES {
            continue;
        } else if ans == IDNO {
            if msg_confirm(
                owner,
                "XÁC NHẬN RIÊNG: Dừng tiến trình Zalo?",
                "Bạn có CHỦ ĐỘNG xác nhận cho FastRestore dừng toàn bộ tiến trình Zalo.exe ngay bây giờ không?\n(Khuyến nghị tự thoát Zalo thủ công trước khi bấm Yes.)",
            ) {
                if let Err(e) = terminate_zalo_processes() {
                    msg_err(owner, "Không dừng được Zalo", &e);
                    return false;
                }
                std::thread::sleep(std::time::Duration::from_millis(250));
                continue;
            }
            return false;
        } else {
            return false;
        }
    }
}
