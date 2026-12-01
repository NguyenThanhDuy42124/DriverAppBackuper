use crate::elevation::is_elevated;
use crate::logger::AppLogger;
use crate::models::{RuntimeMode, SystemInfo};
use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn command_hidden(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub fn normalize_windows_product_name(product_name: &str, build_str: &str) -> String {
    let build_num: u32 = build_str.trim().parse().unwrap_or(0);
    if build_num >= 22000 && product_name.starts_with("Windows 10") {
        product_name.replacen("Windows 10", "Windows 11", 1)
    } else {
        product_name.to_string()
    }
}

pub fn detect_is_winpe() -> bool {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if hklm
            .open_subkey(r"SYSTEM\CurrentControlSet\Control\MiniNT")
            .is_ok()
        {
            return true;
        }
        if hklm
            .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\WinPE")
            .is_ok()
        {
            return true;
        }
    }
    false
}

pub fn get_system_info(logger: &AppLogger) -> SystemInfo {
    let is_winpe = detect_is_winpe();
    let runtime_mode = if is_winpe {
        RuntimeMode::WinPe
    } else {
        RuntimeMode::BootedWindows
    };
    let (manufacturer, model) = read_bios_info();
    let (raw_os, edition_id, display_version, build_number, ubr) = read_os_version_info();
    let os_name = normalize_windows_product_name(&raw_os, &build_number);
    let architecture = detect_architecture();
    let (winget_available, winget_version) = if is_winpe {
        (false, None)
    } else {
        detect_winget()
    };
    let user_profile = std::env::var("USERPROFILE").unwrap_or_default();
    let username = std::env::var("USERNAME").unwrap_or_default();

    SystemInfo {
        runtime_mode,
        is_winpe,
        manufacturer,
        model,
        os_name,
        edition_id,
        display_version,
        build_number,
        ubr,
        architecture,
        is_admin: is_elevated(),
        winget_available,
        winget_version,
        user_profile,
        username,
        log_file_path: logger.log_path().to_string_lossy().to_string(),
    }
}

fn read_bios_info() -> (String, String) {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok(key) = hklm.open_subkey(r"HARDWARE\DESCRIPTION\System\BIOS") {
            let mfg: String = key.get_value("SystemManufacturer").unwrap_or_default();
            let model: String = key.get_value("SystemProductName").unwrap_or_default();
            return (mfg.trim().to_string(), model.trim().to_string());
        }
    }
    ("Unknown".to_string(), "Unknown".to_string())
}

fn read_os_version_info() -> (String, String, String, String, u32) {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok(key) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion") {
            let product_name: String = key
                .get_value("ProductName")
                .unwrap_or_else(|_| "Windows".to_string());
            let edition_id: String = key.get_value("EditionID").unwrap_or_default();
            let display_version: String = key.get_value("DisplayVersion").unwrap_or_default();
            let build_number: String = key.get_value("CurrentBuild").unwrap_or_default();
            let ubr: u32 = key.get_value("UBR").unwrap_or(0);
            return (
                product_name.trim().to_string(),
                edition_id.trim().to_string(),
                display_version.trim().to_string(),
                build_number.trim().to_string(),
                ubr,
            );
        }
    }
    (
        std::env::consts::OS.to_string(),
        String::new(),
        String::new(),
        String::new(),
        0,
    )
}

fn detect_architecture() -> String {
    #[cfg(windows)]
    {
        let arch = std::env::var("PROCESSOR_ARCHITEW6432")
            .or_else(|_| std::env::var("PROCESSOR_ARCHITECTURE"))
            .unwrap_or_else(|_| std::env::consts::ARCH.to_string());
        match arch.to_ascii_uppercase().as_str() {
            "AMD64" | "X86_64" => "x64".to_string(),
            "ARM64" | "AARCH64" => "ARM64".to_string(),
            _ => arch,
        }
    }
    #[cfg(not(windows))]
    {
        std::env::consts::ARCH.to_string()
    }
}

pub fn detect_winget() -> (bool, Option<String>) {
    match command_hidden("winget").arg("--version").output() {
        Ok(out) if out.status.success() => {
            let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
            (true, if ver.is_empty() { None } else { Some(ver) })
        }
        _ => (false, None),
    }
}

pub fn open_folder_safe(folder_path: &Path) -> Result<(), String> {
    let target = if folder_path.is_file() {
        folder_path.parent().unwrap_or(folder_path)
    } else {
        folder_path
    };
    if !target.exists() {
        return Err(format!("Thư mục không tồn tại: {}", target.display()));
    }
    #[cfg(windows)]
    {
        Command::new("explorer.exe")
            .arg(target)
            .spawn()
            .map_err(|e| format!("Không mở được File Explorer: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err("Chỉ hỗ trợ mở thư mục trên Windows.".to_string())
    }
}

const ALLOWED_LOOKUP_PREFIXES: &[&str] = &[
    "https://www.catalog.update.microsoft.com/",
    "https://www.dell.com/support/",
    "https://pcsupport.lenovo.com/",
    "https://support.hp.com/",
    "https://www.asus.com/support/",
    "https://www.acer.com/",
    "https://www.msi.com/support/",
    "https://www.intel.com/content/www/us/en/support/",
    "https://www.realtek.com/",
    "https://support.microsoft.com/",
];

pub fn validate_official_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if ALLOWED_LOOKUP_PREFIXES
        .iter()
        .any(|prefix| trimmed.starts_with(prefix))
    {
        Ok(())
    } else {
        Err("URL tra cứu không nằm trong danh sách nguồn chính thức được phép.".to_string())
    }
}

pub fn open_official_url(url: &str) -> Result<(), String> {
    validate_official_url(url)?;
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let op: Vec<u16> = std::ffi::OsStr::new("open")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let target: Vec<u16> = std::ffi::OsStr::new(url.trim())
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let res = unsafe {
            windows_sys::Win32::UI::Shell::ShellExecuteW(
                std::ptr::null_mut(),
                op.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
            )
        };
        if (res as isize) <= 32 {
            return Err("Không thể mở trình duyệt cho liên kết tra cứu.".to_string());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err("Chỉ hỗ trợ trên Windows.".to_string())
    }
}
