use super::*;

pub fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub fn from_wide(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

pub unsafe fn get_text(hwnd: HWND) -> String {
    let len = GetWindowTextLengthW(hwnd);
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    GetWindowTextW(hwnd, buf.as_mut_ptr(), len + 1);
    from_wide(&buf)
}

pub unsafe fn set_text(hwnd: HWND, text: &str) {
    let w = to_wide_null(text);
    SetWindowTextW(hwnd, w.as_ptr());
}

pub unsafe fn is_checked(hwnd: HWND) -> bool {
    SendMessageW(hwnd, 0x00F0, 0, 0) as usize == BST_CHECKED_U
}

pub unsafe fn set_checked(hwnd: HWND, checked: bool) {
    SendMessageW(
        hwnd,
        0x00F1,
        if checked {
            BST_CHECKED_U
        } else {
            BST_UNCHECKED_U
        },
        0,
    );
}

pub unsafe fn combo_cur_sel(hwnd: HWND) -> i32 {
    SendMessageW(hwnd, 0x0147, 0, 0) as i32
}

pub unsafe fn combo_set_sel(hwnd: HWND, idx: i32) {
    SendMessageW(hwnd, 0x014E, idx as WPARAM, 0);
}

pub unsafe fn combo_reset(hwnd: HWND) {
    SendMessageW(hwnd, 0x014B, 0, 0);
}

pub unsafe fn combo_add(hwnd: HWND, text: &str) {
    let w = to_wide_null(text);
    SendMessageW(hwnd, 0x0143, 0, w.as_ptr() as LPARAM);
}

pub unsafe fn repopulate_combo(hwnd: HWND, items: &[&str]) {
    let cur = combo_cur_sel(hwnd).max(0);
    combo_reset(hwnd);
    for item in items {
        combo_add(hwnd, item);
    }
    let clamped = cur.min((items.len() as i32 - 1).max(0));
    combo_set_sel(hwnd, clamped);
}

pub unsafe fn set_cue(hwnd: HWND, text: &str) {
    let w = to_wide_null(text);
    SendMessageW(hwnd, EM_SETCUEBANNER, 1, w.as_ptr() as LPARAM);
}

pub unsafe fn lv_clear(hwnd: HWND) {
    SendMessageW(hwnd, LVM_DELETEALLITEMS, 0, 0);
}

pub unsafe fn lv_add_col(hwnd: HWND, idx: i32, title: &str, width: i32) {
    let mut w = to_wide_null(title);
    let col = LVCOLUMNW {
        mask: 0x0001 | 0x0002 | 0x0004,
        fmt: LVCFMT_LEFT,
        cx: width,
        pszText: w.as_mut_ptr(),
        cchTextMax: w.len() as i32,
        iSubItem: idx,
        iImage: 0,
        iOrder: 0,
        cxMin: 0,
        cxDefault: 0,
        cxIdeal: 0,
    };
    SendMessageW(
        hwnd,
        LVM_INSERTCOLUMNW,
        idx as WPARAM,
        &col as *const _ as LPARAM,
    );
}

pub unsafe fn lv_set_col_title(hwnd: HWND, idx: i32, title: &str) {
    let mut w = to_wide_null(title);
    let col = LVCOLUMNW {
        mask: 0x0004,
        fmt: LVCFMT_LEFT,
        cx: 0,
        pszText: w.as_mut_ptr(),
        cchTextMax: w.len() as i32,
        iSubItem: idx,
        iImage: 0,
        iOrder: 0,
        cxMin: 0,
        cxDefault: 0,
        cxIdeal: 0,
    };
    SendMessageW(
        hwnd,
        LVM_SETCOLUMNW_U,
        idx as WPARAM,
        &col as *const _ as LPARAM,
    );
}

pub unsafe fn lv_set_col_w(hwnd: HWND, idx: i32, width: i32) {
    SendMessageW(
        hwnd,
        LVM_SETCOLUMNWIDTH_U,
        idx as WPARAM,
        width.max(32) as LPARAM,
    );
}

pub unsafe fn lv_insert_row(hwnd: HWND, row: i32, cols: &[&str], checked: Option<bool>) {
    let mut first_w = to_wide_null(cols.first().copied().unwrap_or(""));
    let item = LVITEMW {
        mask: LVIF_TEXT,
        iItem: row,
        iSubItem: 0,
        state: 0,
        stateMask: 0,
        pszText: first_w.as_mut_ptr(),
        cchTextMax: first_w.len() as i32,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: std::ptr::null_mut(),
        piColFmt: std::ptr::null_mut(),
        iGroup: 0,
    };
    let inserted = SendMessageW(hwnd, LVM_INSERTITEMW, 0, &item as *const _ as LPARAM) as i32;
    if inserted < 0 {
        return;
    }
    for (col_idx, txt) in cols.iter().enumerate().skip(1) {
        let mut sub_w = to_wide_null(txt);
        let sub = LVITEMW {
            mask: LVIF_TEXT,
            iItem: inserted,
            iSubItem: col_idx as i32,
            state: 0,
            stateMask: 0,
            pszText: sub_w.as_mut_ptr(),
            cchTextMax: sub_w.len() as i32,
            iImage: 0,
            lParam: 0,
            iIndent: 0,
            iGroupId: 0,
            cColumns: 0,
            puColumns: std::ptr::null_mut(),
            piColFmt: std::ptr::null_mut(),
            iGroup: 0,
        };
        SendMessageW(
            hwnd,
            LVM_SETITEMTEXTW,
            inserted as WPARAM,
            &sub as *const _ as LPARAM,
        );
    }
    if let Some(chk) = checked {
        lv_set_checked(hwnd, inserted, chk);
    }
}

pub unsafe fn lv_set_checked(hwnd: HWND, row: i32, checked: bool) {
    let item = LVITEMW {
        mask: LVIF_STATE,
        iItem: row,
        iSubItem: 0,
        state: ((if checked { 2 } else { 1 }) << 12) as u32,
        stateMask: LVIS_STATEIMAGEMASK,
        pszText: std::ptr::null_mut(),
        cchTextMax: 0,
        iImage: 0,
        lParam: 0,
        iIndent: 0,
        iGroupId: 0,
        cColumns: 0,
        puColumns: std::ptr::null_mut(),
        piColFmt: std::ptr::null_mut(),
        iGroup: 0,
    };
    SendMessageW(
        hwnd,
        LVM_SETITEMSTATE,
        row as WPARAM,
        &item as *const _ as LPARAM,
    );
}

pub unsafe fn lv_is_checked(hwnd: HWND, row: i32) -> bool {
    let state = SendMessageW(
        hwnd,
        LVM_GETITEMSTATE_U,
        row as WPARAM,
        LVIS_STATEIMAGEMASK as LPARAM,
    ) as u32;
    (state >> 12) == 2
}

pub unsafe fn lv_selected_row(hwnd: HWND) -> Option<i32> {
    let idx = SendMessageW(hwnd, LVM_GETNEXTITEM, usize::MAX, LVNI_SELECTED as LPARAM) as i32;
    if idx >= 0 {
        Some(idx)
    } else {
        None
    }
}

pub unsafe fn measure_text_px(hwnd: HWND, font: HFONT, text: &str) -> (i32, i32) {
    if text.is_empty() {
        return (0, 16);
    }
    let hdc = GetDC(hwnd);
    let old = SelectObject(hdc, font as _);
    let w: Vec<u16> = OsStr::new(text).encode_wide().collect();
    let mut sz: SIZE = std::mem::zeroed();
    GetTextExtentPoint32W(hdc, w.as_ptr(), w.len() as i32, &mut sz);
    SelectObject(hdc, old);
    ReleaseDC(hwnd, hdc);
    (sz.cx, sz.cy)
}

pub unsafe fn measure_wrapped_h(hwnd: HWND, font: HFONT, text: &str, max_w: i32) -> i32 {
    if text.is_empty() || max_w <= 20 {
        return 20;
    }
    let hdc = GetDC(hwnd);
    let old = SelectObject(hdc, font as _);
    let mut w: Vec<u16> = OsStr::new(text).encode_wide().collect();
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: max_w.max(60),
        bottom: 0,
    };
    DrawTextW(
        hdc,
        w.as_mut_ptr(),
        w.len() as i32,
        &mut rc,
        DT_CALCRECT | DT_WORDBREAK,
    );
    SelectObject(hdc, old);
    ReleaseDC(hwnd, hdc);
    (rc.bottom - rc.top).max(16) + 4
}

pub unsafe fn pick_folder(owner: HWND, title: &str) -> Option<String> {
    let title_w = to_wide_null(title);
    let mut display = [0u16; 260];
    let mut bi: BROWSEINFOW = std::mem::zeroed();
    bi.hwndOwner = owner;
    bi.pszDisplayName = display.as_mut_ptr();
    bi.lpszTitle = title_w.as_ptr();
    bi.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE | BIF_EDITBOX;
    let pidl = SHBrowseForFolderW(&bi);
    if pidl.is_null() {
        return None;
    }
    let mut path_buf = [0u16; 1024];
    let ok = SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr());
    CoTaskMemFree(pidl as _);
    if ok != 0 {
        let s = from_wide(&path_buf);
        if !s.is_empty() {
            return Some(s);
        }
    }
    None
}

pub unsafe fn pick_open_file_in_dir(
    owner: HWND,
    title: &str,
    filter_pairs: &[u16],
    initial_dir: Option<&Path>,
) -> Option<String> {
    let mut file_buf = [0u16; 1024];
    let title_w = to_wide_null(title);
    let init_w = initial_dir.map(|p| to_wide_null(&p.to_string_lossy()));
    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter_pairs.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = title_w.as_ptr();
    if let Some(ref dir_w) = init_w {
        ofn.lpstrInitialDir = dir_w.as_ptr();
    }
    ofn.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST;
    if GetOpenFileNameW(&mut ofn) != 0 {
        Some(from_wide(&file_buf))
    } else {
        None
    }
}

pub unsafe fn pick_open_file(owner: HWND, title: &str, filter_pairs: &[u16]) -> Option<String> {
    pick_open_file_in_dir(owner, title, filter_pairs, None)
}

pub unsafe fn pick_save_json_file(owner: HWND, title: &str, default_name: &str) -> Option<String> {
    let mut file_buf = [0u16; 1024];
    let def_w = to_wide_null(default_name);
    let copy_len = def_w.len().min(file_buf.len());
    file_buf[..copy_len].copy_from_slice(&def_w[..copy_len]);
    let filter: Vec<u16> = "JSON (*.json)\0*.json\0All (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let ext_w = to_wide_null("json");
    let title_w = to_wide_null(title);
    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = title_w.as_ptr();
    ofn.lpstrDefExt = ext_w.as_ptr();
    ofn.Flags = OFN_EXPLORER | OFN_OVERWRITEPROMPT;
    if GetSaveFileNameW(&mut ofn) != 0 {
        Some(from_wide(&file_buf))
    } else {
        None
    }
}

pub unsafe fn msg_info(owner: HWND, title: &str, text: &str) {
    let t = to_wide_null(title);
    let m = to_wide_null(text);
    MessageBoxW(owner, m.as_ptr(), t.as_ptr(), MB_ICONINFORMATION);
}

pub unsafe fn msg_err(owner: HWND, title: &str, text: &str) {
    let t = to_wide_null(title);
    let m = to_wide_null(text);
    MessageBoxW(owner, m.as_ptr(), t.as_ptr(), MB_ICONERROR);
}

pub unsafe fn msg_confirm(owner: HWND, title: &str, text: &str) -> bool {
    let t = to_wide_null(title);
    let m = to_wide_null(text);
    MessageBoxW(owner, m.as_ptr(), t.as_ptr(), MB_YESNO | MB_ICONWARNING) == IDYES
}

pub unsafe fn create_ctrl(
    class: &str,
    text: &str,
    style: u32,
    ex_style: u32,
    parent: HWND,
    id: i32,
    font: HFONT,
) -> HWND {
    let c = to_wide_null(class);
    let t = to_wide_null(text);
    let mut final_style = WS_CHILD | WS_VISIBLE | style;
    if class.eq_ignore_ascii_case("STATIC") {
        final_style |= SS_NOPREFIX_U;
        if id == IDC_LBL_SYS {
            final_style |= SS_ENDELLIPSIS_U;
        }
    }
    let h = CreateWindowExW(
        ex_style,
        c.as_ptr(),
        t.as_ptr(),
        final_style,
        0,
        0,
        100,
        24,
        parent,
        id as isize as HMENU,
        GetModuleHandleW(std::ptr::null()),
        std::ptr::null(),
    );
    SendMessageW(h, WM_SETFONT, font as WPARAM, 1);
    h
}

pub unsafe fn create_btn(
    st: &mut AppUiState,
    id: i32,
    role: BtnRole,
    text: &str,
    font: HFONT,
) -> HWND {
    st.btn_roles.insert(id, role);
    st.btn_titles.insert(id, text.to_string());
    create_ctrl(
        "BUTTON",
        text,
        (BS_OWNERDRAW as u32) | WS_TABSTOP,
        0,
        st.hwnd,
        id,
        font,
    )
}

pub unsafe fn create_listview(parent: HWND, id: i32, checkboxes: bool, font: HFONT) -> HWND {
    let t = to_wide_null("");
    let h = CreateWindowExW(
        0,
        WC_LISTVIEWW,
        t.as_ptr(),
        WS_CHILD
            | WS_VISIBLE
            | WS_BORDER
            | WS_TABSTOP
            | LVS_REPORT
            | LVS_SINGLESEL
            | LVS_SHOWSELALWAYS,
        0,
        0,
        200,
        200,
        parent,
        id as isize as HMENU,
        GetModuleHandleW(std::ptr::null()),
        std::ptr::null(),
    );
    SendMessageW(h, WM_SETFONT, font as WPARAM, 1);
    let mut ex = LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER;
    if checkboxes {
        ex |= LVS_EX_CHECKBOXES;
    }
    SendMessageW(h, LVM_SETEXTENDEDLISTVIEWSTYLE, ex as WPARAM, ex as LPARAM);
    h
}

pub fn tone_palette(tone: StatusTone) -> (u32, u32, u32) {
    match tone {
        StatusTone::Ready => (COL_READY_BG, COL_READY_BD, COL_READY_FG),
        StatusTone::Info => (COL_INFO_BG, COL_INFO_BD, COL_INFO_FG),
        StatusTone::Warn => (COL_WARN_BG, COL_WARN_BD, COL_WARN_FG),
        StatusTone::Error => (COL_ERR_BG, COL_ERR_BD, COL_ERR_FG),
    }
}

pub unsafe fn draw_round_box(
    hdc: *mut core::ffi::c_void,
    rc: &RECT,
    bg: u32,
    bd: u32,
    radius: i32,
) {
    let br = CreateSolidBrush(bg);
    let pen = CreatePen(PS_SOLID, 1, bd);
    let old_br = SelectObject(hdc, br as _);
    let old_pen = SelectObject(hdc, pen as _);
    RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, radius, radius);
    SelectObject(hdc, old_br);
    SelectObject(hdc, old_pen);
    DeleteObject(br as _);
    DeleteObject(pen as _);
}

pub unsafe fn draw_owner_item(st: &AppUiState, dis: &DRAWITEMSTRUCT) {
    let id = dis.CtlID as i32;
    let rc = dis.rcItem;
    let hdc = dis.hDC;

    if id == IDC_TOP_BADGE || id == IDC_FOOTER_BADGE {
        let (tone, txt) = if id == IDC_TOP_BADGE {
            (st.top_badge_tone, st.top_badge_text.as_str())
        } else {
            (st.status_tone, st.footer_badge_text.as_str())
        };
        let (bg, bd, fg) = tone_palette(tone);
        let outer_br = CreateSolidBrush(COL_BG_WINDOW);
        FillRect(hdc, &rc, outer_br);
        DeleteObject(outer_br as _);
        draw_round_box(hdc, &rc, bg, bd, 10);
        let old_f = SelectObject(hdc, st.font_bold as _);
        SetBkMode(hdc, TRANSPARENT as i32);
        SetTextColor(hdc, fg);
        let mut w: Vec<u16> = OsStr::new(txt).encode_wide().collect();
        let mut trc = rc;
        DrawTextW(
            hdc,
            w.as_mut_ptr(),
            w.len() as i32,
            &mut trc,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX_U,
        );
        SelectObject(hdc, old_f);
        return;
    }

    let role = st.btn_roles.get(&id).copied().unwrap_or(BtnRole::Secondary);
    let disabled = (dis.itemState & ODS_DISABLED_U) != 0;
    let pressed = (dis.itemState & ODS_SELECTED_U) != 0;
    let focused = (dis.itemState & ODS_FOCUS_U) != 0;

    let parent_bg = if st.surface_ctrls.contains(&id) {
        COL_BG_SURFACE
    } else if st.subtle_ctrls.contains(&id) {
        COL_BG_SUBTLE
    } else if st.warn_ctrls.contains(&id) {
        COL_WARN_BG
    } else if st.info_ctrls.contains(&id) {
        COL_INFO_BG
    } else {
        COL_BG_WINDOW
    };
    let pbr = CreateSolidBrush(parent_bg);
    FillRect(hdc, &rc, pbr);
    DeleteObject(pbr as _);

    let (bg, bd, fg) = if disabled {
        (COL_DISABLED_BG, COL_BORDER, COL_DISABLED_FG)
    } else {
        match role {
            BtnRole::Primary => (
                if pressed {
                    COL_ACCENT_PRESS
                } else {
                    COL_ACCENT
                },
                if pressed {
                    COL_ACCENT_PRESS
                } else {
                    COL_ACCENT
                },
                COL_BG_SURFACE,
            ),
            BtnRole::Secondary => (
                if pressed {
                    COL_BTN_PRESS
                } else {
                    COL_BG_SURFACE
                },
                COL_BORDER_BTN,
                COL_INK,
            ),
            BtnRole::Subtle => (
                if pressed {
                    COL_BTN_PRESS
                } else {
                    COL_BG_SUBTLE
                },
                COL_BORDER,
                COL_INK,
            ),
        }
    };

    draw_round_box(hdc, &rc, bg, bd, 6);

    let title = st
        .btn_titles
        .get(&id)
        .cloned()
        .unwrap_or_else(|| get_text(dis.hwndItem));
    let font = if role == BtnRole::Primary {
        st.font_bold
    } else {
        st.font_body
    };
    let old_f = SelectObject(hdc, font as _);
    SetBkMode(hdc, TRANSPARENT as i32);
    SetTextColor(hdc, fg);
    let mut w: Vec<u16> = OsStr::new(&title).encode_wide().collect();
    let mut trc = RECT {
        left: rc.left + 6,
        top: rc.top + 2,
        right: rc.right - 6,
        bottom: rc.bottom - 2,
    };
    DrawTextW(
        hdc,
        w.as_mut_ptr(),
        w.len() as i32,
        &mut trc,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX_U,
    );
    SelectObject(hdc, old_f);

    if focused && !disabled {
        let frc = RECT {
            left: rc.left + 3,
            top: rc.top + 3,
            right: rc.right - 3,
            bottom: rc.bottom - 3,
        };
        if role == BtnRole::Primary {
            let fbr = CreateSolidBrush(COL_BG_SURFACE);
            FrameRect(hdc, &frc, fbr);
            DeleteObject(fbr as _);
        } else {
            DrawFocusRect(hdc, &frc);
        }
    }
}

pub unsafe fn create_ui_font(dpi: i32, pt: i32, weight: u32) -> HFONT {
    let font_name = to_wide_null("Segoe UI");
    let f = CreateFontW(
        -(pt * dpi) / 72,
        0,
        0,
        0,
        weight as i32,
        0,
        0,
        0,
        DEFAULT_CHARSET as u32,
        0,
        0,
        5,
        0,
        font_name.as_ptr(),
    );
    if f.is_null() {
        GetStockObject(DEFAULT_GUI_FONT) as HFONT
    } else {
        f
    }
}

pub unsafe extern "system" fn apply_font_cb(hwnd: HWND, lparam: LPARAM) -> i32 {
    SendMessageW(hwnd, WM_SETFONT, lparam as WPARAM, 0);
    1
}

pub unsafe fn paint_surface(
    hdc: windows_sys::Win32::Graphics::Gdi::HDC,
    rc: &RECT,
    st: &AppUiState,
) {
    FillRect(hdc, rc, st.br_window);
    for card in &st.cards {
        draw_round_box(hdc, &card.rect, card.bg, card.border, 8);
    }
}
