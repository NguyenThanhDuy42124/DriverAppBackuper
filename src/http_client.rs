use std::ffi::c_void;
use std::fs::File;
use std::io::Write;
use std::path::Path;

#[cfg(windows)]
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
#[cfg(windows)]
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

#[derive(Debug, Clone)]
pub struct ParsedHttpsUrl {
    pub host: String,
    pub port: u16,
    pub path_and_query: String,
    pub is_https: bool,
}

pub fn parse_url(url: &str) -> Result<ParsedHttpsUrl, String> {
    let trimmed = url.trim();
    let (is_https, rest) = if let Some(r) = trimmed.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = trimmed.strip_prefix("http://") {
        (false, r)
    } else {
        return Err(format!("URL không hợp lệ: {trimmed}"));
    };

    let (host_port, path_part) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };

    if host_port.is_empty() {
        return Err(format!("Thiếu hostname trong URL: {trimmed}"));
    }

    let (host, port) = match host_port.split_once(':') {
        Some((h, p)) => {
            let parsed = p
                .parse::<u16>()
                .map_err(|_| format!("Port không hợp lệ trong URL: {trimmed}"))?;
            (h.to_string(), parsed)
        }
        None => (host_port.to_string(), if is_https { 443 } else { 80 }),
    };

    Ok(ParsedHttpsUrl {
        host,
        port,
        path_and_query: path_part.to_string(),
        is_https,
    })
}

pub fn http_get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    http_stream_get(url, |chunk| {
        out.extend_from_slice(chunk);
        Ok(())
    })?;
    Ok(out)
}

pub fn http_get_text(url: &str) -> Result<String, String> {
    let bytes = http_get_bytes(url)?;
    String::from_utf8(bytes).map_err(|e| format!("Nội dung phản hồi không phải UTF-8: {e}"))
}

pub fn http_download_to_file(url: &str, dest_path: &Path) -> Result<u64, String> {
    if let Some(parent) = dest_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Không tạo được thư mục tải xuống: {e}"))?;
    }
    let tmp_path = dest_path.with_extension("part");
    let mut file =
        File::create(&tmp_path).map_err(|e| format!("Không tạo được file tạm tải xuống: {e}"))?;
    let mut total = 0u64;

    let res = http_stream_get(url, |chunk| {
        file.write_all(chunk)
            .map_err(|e| format!("Lỗi ghi dữ liệu tải xuống: {e}"))?;
        total += chunk.len() as u64;
        Ok(())
    });

    drop(file);
    match res {
        Ok(()) => {
            if dest_path.exists() {
                let _ = std::fs::remove_file(dest_path);
            }
            std::fs::rename(&tmp_path, dest_path)
                .map_err(|e| format!("Không đổi tên file tải hoàn chỉnh: {e}"))?;
            Ok(total)
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp_path);
            Err(e)
        }
    }
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(windows)]
type HInternet = *mut c_void;

#[cfg(windows)]
struct WinHttpLibrary {
    module: HMODULE,
    open: unsafe extern "system" fn(*const u16, u32, *const u16, *const u16, u32) -> HInternet,
    connect: unsafe extern "system" fn(HInternet, *const u16, u16, u32) -> HInternet,
    open_request: unsafe extern "system" fn(
        HInternet,
        *const u16,
        *const u16,
        *const u16,
        *const u16,
        *const *const u16,
        u32,
    ) -> HInternet,
    send_request: unsafe extern "system" fn(
        HInternet,
        *const u16,
        u32,
        *const c_void,
        u32,
        u32,
        usize,
    ) -> i32,
    receive_response: unsafe extern "system" fn(HInternet, *mut c_void) -> i32,
    query_headers: unsafe extern "system" fn(
        HInternet,
        u32,
        *const u16,
        *mut c_void,
        *mut u32,
        *mut u32,
    ) -> i32,
    set_option: unsafe extern "system" fn(HInternet, u32, *const c_void, u32) -> i32,
    query_data_available: unsafe extern "system" fn(HInternet, *mut u32) -> i32,
    read_data: unsafe extern "system" fn(HInternet, *mut c_void, u32, *mut u32) -> i32,
    close_handle: unsafe extern "system" fn(HInternet) -> i32,
}

#[cfg(windows)]
impl Drop for WinHttpLibrary {
    fn drop(&mut self) {
        if !self.module.is_null() {
            unsafe { FreeLibrary(self.module) };
        }
    }
}

#[cfg(windows)]
impl WinHttpLibrary {
    fn load() -> Result<Self, String> {
        let dll = to_wide_null("winhttp.dll");
        let module = unsafe { LoadLibraryW(dll.as_ptr()) };
        if module.is_null() {
            return Err(
                "Không nạp được winhttp.dll (môi trường hiện tại không hỗ trợ WinHTTP trực tuyến)."
                    .to_string(),
            );
        }

        macro_rules! load_sym {
            ($name:literal, $ty:ty) => {{
                let proc = unsafe { GetProcAddress(module, concat!($name, "\0").as_ptr()) };
                match proc {
                    Some(f) => unsafe {
                        std::mem::transmute::<unsafe extern "system" fn() -> isize, $ty>(f)
                    },
                    None => {
                        unsafe { FreeLibrary(module) };
                        return Err(format!("Thiếu hàm {} trong winhttp.dll", $name));
                    }
                }
            }};
        }

        Ok(Self {
            module,
            open: load_sym!(
                "WinHttpOpen",
                unsafe extern "system" fn(
                    *const u16,
                    u32,
                    *const u16,
                    *const u16,
                    u32,
                ) -> HInternet
            ),
            connect: load_sym!(
                "WinHttpConnect",
                unsafe extern "system" fn(HInternet, *const u16, u16, u32) -> HInternet
            ),
            open_request: load_sym!(
                "WinHttpOpenRequest",
                unsafe extern "system" fn(
                    HInternet,
                    *const u16,
                    *const u16,
                    *const u16,
                    *const u16,
                    *const *const u16,
                    u32,
                ) -> HInternet
            ),
            send_request: load_sym!(
                "WinHttpSendRequest",
                unsafe extern "system" fn(
                    HInternet,
                    *const u16,
                    u32,
                    *const c_void,
                    u32,
                    u32,
                    usize,
                ) -> i32
            ),
            receive_response: load_sym!(
                "WinHttpReceiveResponse",
                unsafe extern "system" fn(HInternet, *mut c_void) -> i32
            ),
            query_headers: load_sym!(
                "WinHttpQueryHeaders",
                unsafe extern "system" fn(
                    HInternet,
                    u32,
                    *const u16,
                    *mut c_void,
                    *mut u32,
                    *mut u32,
                ) -> i32
            ),
            set_option: load_sym!(
                "WinHttpSetOption",
                unsafe extern "system" fn(HInternet, u32, *const c_void, u32) -> i32
            ),
            query_data_available: load_sym!(
                "WinHttpQueryDataAvailable",
                unsafe extern "system" fn(HInternet, *mut u32) -> i32
            ),
            read_data: load_sym!(
                "WinHttpReadData",
                unsafe extern "system" fn(HInternet, *mut c_void, u32, *mut u32) -> i32
            ),
            close_handle: load_sym!(
                "WinHttpCloseHandle",
                unsafe extern "system" fn(HInternet) -> i32
            ),
        })
    }
}

#[cfg(windows)]
struct WinHttpHandle<'a>(&'a WinHttpLibrary, HInternet);

#[cfg(windows)]
impl Drop for WinHttpHandle<'_> {
    fn drop(&mut self) {
        if !self.1.is_null() {
            unsafe { (self.0.close_handle)(self.1) };
        }
    }
}

fn http_stream_get<F>(url: &str, mut on_chunk: F) -> Result<(), String>
where
    F: FnMut(&[u8]) -> Result<(), String>,
{
    #[cfg(windows)]
    {
        const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
        const WINHTTP_FLAG_SECURE: u32 = 0x00800000;
        const WINHTTP_OPTION_REDIRECT_POLICY: u32 = 88;
        const WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS: u32 = 2;
        const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
        const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x20000000;

        let parsed = parse_url(url)?;
        let lib = WinHttpLibrary::load()?;

        let ua = to_wide_null("FastRestore/2.0");
        let h_session = unsafe {
            (lib.open)(
                ua.as_ptr(),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                std::ptr::null(),
                std::ptr::null(),
                0,
            )
        };
        if h_session.is_null() {
            return Err("WinHttpOpen thất bại.".to_string());
        }
        let session = WinHttpHandle(&lib, h_session);

        let host_w = to_wide_null(&parsed.host);
        let h_connect = unsafe { (lib.connect)(session.1, host_w.as_ptr(), parsed.port, 0) };
        if h_connect.is_null() {
            return Err(format!("Không kết nối được tới máy chủ {}", parsed.host));
        }
        let connect = WinHttpHandle(&lib, h_connect);

        let verb = to_wide_null("GET");
        let path_w = to_wide_null(&parsed.path_and_query);
        let flags = if parsed.is_https {
            WINHTTP_FLAG_SECURE
        } else {
            0
        };
        let h_req = unsafe {
            (lib.open_request)(
                connect.1,
                verb.as_ptr(),
                path_w.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                flags,
            )
        };
        if h_req.is_null() {
            return Err("WinHttpOpenRequest thất bại.".to_string());
        }
        let req = WinHttpHandle(&lib, h_req);

        let redirect_policy = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        unsafe {
            (lib.set_option)(
                req.1,
                WINHTTP_OPTION_REDIRECT_POLICY,
                (&redirect_policy as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );
        }

        let headers = to_wide_null("Accept: application/json, */*\r\n");
        let sent = unsafe {
            (lib.send_request)(req.1, headers.as_ptr(), u32::MAX, std::ptr::null(), 0, 0, 0)
        };
        if sent == 0 {
            return Err(format!(
                "Gửi yêu cầu HTTP thất bại tới {} (có thể do mất mạng hoặc TLS).",
                parsed.host
            ));
        }

        if unsafe { (lib.receive_response)(req.1, std::ptr::null_mut()) } == 0 {
            return Err(format!("Không nhận được phản hồi từ {}.", parsed.host));
        }

        let mut status_code: u32 = 0;
        let mut status_size: u32 = std::mem::size_of::<u32>() as u32;
        unsafe {
            (lib.query_headers)(
                req.1,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                std::ptr::null(),
                (&mut status_code as *mut u32).cast(),
                &mut status_size,
                std::ptr::null_mut(),
            );
        }
        if status_code >= 400 {
            return Err(format!(
                "Máy chủ {} trả về mã HTTP {status_code}.",
                parsed.host
            ));
        }

        loop {
            let mut avail: u32 = 0;
            if unsafe { (lib.query_data_available)(req.1, &mut avail) } == 0 {
                return Err("Lỗi đọc kích thước dữ liệu WinHTTP.".to_string());
            }
            if avail == 0 {
                break;
            }
            let mut buf = vec![0u8; avail as usize];
            let mut read: u32 = 0;
            if unsafe { (lib.read_data)(req.1, buf.as_mut_ptr().cast(), avail, &mut read) } == 0 {
                return Err("Lỗi đọc dữ liệu phản hồi WinHTTP.".to_string());
            }
            if read == 0 {
                break;
            }
            on_chunk(&buf[..read as usize])?;
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (url, &mut on_chunk);
        Err("Chỉ hỗ trợ WinHTTP trên Windows.".to_string())
    }
}
