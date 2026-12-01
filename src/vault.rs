use crate::apps::{
    is_symlink_or_reparse_point, parse_safe_relative_segments, resolve_relative_to_manifest,
};
use crate::logger::AppLogger;
use crate::models::{
    EncryptedVaultEnvelope, SshFileCandidate, SshVaultEntry, VaultCipherInfo, VaultCreateResult,
    VaultKdfParams, VaultPayload, VaultPublicMeta, VaultRestoreResult, WifiProfileCandidate,
    WifiVaultEntry,
};
use crate::system::command_hidden;
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use chrono::Local;
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use zeroize::{Zeroize, Zeroizing};

pub const VAULT_FORMAT_ID: &str = "fastrestore_vault_v1";
pub const VAULT_SCHEMA_VERSION: u32 = 1;
pub const VAULT_DEFAULT_FILE_NAME: &str = "fastrestore-secrets.frvault";
pub const VAULT_DEFAULT_MEM_KIB: u32 = 65536;
pub const VAULT_DEFAULT_ITERATIONS: u32 = 3;
pub const VAULT_DEFAULT_PARALLELISM: u32 = 1;

pub fn parse_wifi_profiles_output(output: &str) -> Vec<WifiProfileCandidate> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut current_iface = "Wi-Fi".to_string();

    for raw in output.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("profiles on interface ") {
            if let Some(rest) = trimmed
                .strip_prefix("Profiles on interface ")
                .or_else(|| trimmed.split_once("interface ").map(|(_, r)| r))
            {
                let iface = rest.trim_end_matches(':').trim();
                if !iface.is_empty() {
                    current_iface = iface.to_string();
                }
            }
            continue;
        }
        let Some((k, v)) = trimmed.split_once(':') else {
            continue;
        };
        let key_lower = k.trim().to_ascii_lowercase();
        if key_lower == "all user profile" || key_lower == "user profile" {
            let prof = v.trim().to_string();
            if !prof.is_empty() {
                let dedup = format!("{}\n{}", current_iface.to_ascii_lowercase(), prof);
                if seen.insert(dedup) {
                    out.push(WifiProfileCandidate {
                        profile_name: prof,
                        interface_name: current_iface.clone(),
                    });
                }
            }
        }
    }
    out
}

pub fn list_wifi_profiles() -> Vec<WifiProfileCandidate> {
    #[cfg(windows)]
    {
        if let Ok(out) = command_hidden("netsh")
            .args(["wlan", "show", "profiles"])
            .output()
        {
            if out.status.success() || !out.stdout.is_empty() {
                let text = String::from_utf8_lossy(&out.stdout);
                return parse_wifi_profiles_output(&text);
            }
        }
    }
    Vec::new()
}

pub fn is_likely_private_ssh_key(file_name: &str, bytes_prefix: &[u8]) -> bool {
    let lower = file_name.to_ascii_lowercase();
    if lower.ends_with(".pub")
        || matches!(
            lower.as_str(),
            "known_hosts" | "known_hosts.old" | "config" | "authorized_keys" | "authorized_keys2"
        )
    {
        return false;
    }
    if lower.ends_with(".pem")
        || lower.ends_with(".key")
        || lower.ends_with(".ppk")
        || lower.starts_with("id_")
    {
        return true;
    }
    let header = String::from_utf8_lossy(bytes_prefix);
    header.contains("-----BEGIN ") && header.contains("PRIVATE KEY")
}

pub fn list_ssh_candidates(ssh_dir: &Path) -> Vec<SshFileCandidate> {
    let mut out = Vec::new();
    if !ssh_dir.is_dir() || is_symlink_or_reparse_point(ssh_dir) {
        return out;
    }
    let Ok(entries) = fs::read_dir(ssh_dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if is_symlink_or_reparse_point(&path) {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        let file_name = entry.file_name().to_string_lossy().to_string();
        if file_name.is_empty() || file_name.starts_with('.') {
            continue;
        }
        let mut prefix = [0u8; 256];
        let prefix_slice = if let Ok(mut f) = fs::File::open(&path) {
            use std::io::Read;
            let n = f.read(&mut prefix).unwrap_or(0);
            &prefix[..n]
        } else {
            &[]
        };
        let is_priv = is_likely_private_ssh_key(&file_name, prefix_slice);
        out.push(SshFileCandidate {
            rel_path: format!(".ssh/{file_name}"),
            file_name,
            full_path: path.to_string_lossy().to_string(),
            size_bytes: meta.len(),
            is_private_key: is_priv,
        });
    }
    out.sort_by(|a, b| {
        a.file_name
            .to_ascii_lowercase()
            .cmp(&b.file_name.to_ascii_lowercase())
    });
    out
}

pub struct RestrictedWlanTempDir {
    path: PathBuf,
}

impl RestrictedWlanTempDir {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn create_under(base_dir: &Path) -> Result<Self, String> {
        if fs::symlink_metadata(base_dir).is_ok() {
            if is_symlink_or_reparse_point(base_dir) {
                return Err(format!(
                    "Từ chối tạo thư mục tạm qua symlink/junction: {}",
                    base_dir.display()
                ));
            }
        } else {
            fs::create_dir_all(base_dir).map_err(|e| {
                format!(
                    "Không tạo được thư mục gốc tạm trên máy nguồn ({}): {e}",
                    base_dir.display()
                )
            })?;
        }
        if is_symlink_or_reparse_point(base_dir) {
            return Err("Thư mục gốc tạm không hợp lệ (reparse point).".to_string());
        }

        let mut rnd = [0u8; 6];
        getrandom::getrandom(&mut rnd)
            .map_err(|e| format!("Lỗi sinh tên thư mục tạm ngẫu nhiên: {e}"))?;
        let dir_name = format!("tmp-wlan-{}-{}", std::process::id(), hex::encode(rnd));
        let dir_path = base_dir.join(dir_name);

        #[cfg(windows)]
        {
            create_owner_only_dir_windows(&dir_path)?;
        }
        #[cfg(not(windows))]
        {
            fs::create_dir(&dir_path)
                .map_err(|e| format!("Không tạo được thư mục tạm hạn chế quyền: {e}"))?;
        }

        if is_symlink_or_reparse_point(&dir_path) {
            let _ = fs::remove_dir_all(&dir_path);
            return Err("Thư mục tạm bị phát hiện là reparse point.".to_string());
        }

        Ok(Self { path: dir_path })
    }

    pub fn create_default_local() -> Result<Self, String> {
        let local_app = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .ok_or_else(|| {
                "Không xác định được %LOCALAPPDATA% trên máy nguồn để tạo vùng tạm bảo mật."
                    .to_string()
            })?;
        let base = local_app.join("FastRestore");
        Self::create_under(&base)
    }

    pub fn wipe_contents(&self) {
        wipe_directory_files(&self.path);
    }
}

impl Drop for RestrictedWlanTempDir {
    fn drop(&mut self) {
        wipe_directory_files(&self.path);
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn wipe_file_zero_and_remove(path: &Path) {
    if is_symlink_or_reparse_point(path) {
        let _ = fs::remove_file(path);
        return;
    }
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.is_file() {
            let len = meta.len() as usize;
            if len > 0 {
                if let Ok(mut f) = fs::OpenOptions::new().write(true).open(path) {
                    let zeros = vec![0u8; len.min(65536)];
                    let mut rem = len;
                    while rem > 0 {
                        let chunk = rem.min(zeros.len());
                        if f.write_all(&zeros[..chunk]).is_err() {
                            break;
                        }
                        rem -= chunk;
                    }
                    let _ = f.flush();
                }
            }
            let _ = fs::remove_file(path);
        }
    }
}

fn wipe_directory_files(dir: &Path) {
    if is_symlink_or_reparse_point(dir) {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if is_symlink_or_reparse_point(&p) {
            let _ = fs::remove_dir(&p).or_else(|_| fs::remove_file(&p));
        } else if p.is_dir() {
            wipe_directory_files(&p);
            let _ = fs::remove_dir(&p);
        } else {
            wipe_file_zero_and_remove(&p);
        }
    }
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(windows)]
pub(crate) fn current_user_sid_string_windows() -> Result<String, String> {
    use windows_sys::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL};
    use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows_sys::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err("Không đọc được token tiến trình hiện tại để khóa DACL.".to_string());
        }
        let mut needed: u32 = 0;
        GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut needed);
        if needed == 0 {
            CloseHandle(token);
            return Err("TokenUser trả về kích thước 0.".to_string());
        }
        let mut buf = vec![0u8; needed as usize];
        let ok = GetTokenInformation(
            token,
            TokenUser,
            buf.as_mut_ptr().cast(),
            needed,
            &mut needed,
        );
        CloseHandle(token);
        if ok == 0 {
            return Err("Không lấy được User SID hiện tại.".to_string());
        }
        let tu = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut str_ptr: *mut u16 = std::ptr::null_mut();
        if ConvertSidToStringSidW(tu.User.Sid, &mut str_ptr) == 0 || str_ptr.is_null() {
            return Err("Không chuyển đổi được User SID sang SDDL.".to_string());
        }
        let mut len = 0usize;
        while *str_ptr.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(str_ptr, len);
        let sid_str = String::from_utf16_lossy(slice);
        LocalFree(str_ptr as HLOCAL);
        Ok(sid_str)
    }
}

#[cfg(windows)]
fn create_owner_only_dir_windows(dir_path: &Path) -> Result<(), String> {
    use windows_sys::Win32::Foundation::{LocalFree, HLOCAL};
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW,
        SDDL_REVISION_1, SE_FILE_OBJECT,
    };
    use windows_sys::Win32::Security::{
        AclSizeInformation, GetAclInformation, GetSecurityDescriptorControl, ACL,
        ACL_SIZE_INFORMATION, DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES,
        SECURITY_DESCRIPTOR_CONTROL, SE_DACL_PROTECTED,
    };
    use windows_sys::Win32::Storage::FileSystem::CreateDirectoryW;

    let sid = current_user_sid_string_windows()?;
    // Protected DACL ("D:P") blocking inherited permissions, Grant Full Control only to current user SID
    let sddl = format!("D:P(A;OICI;GA;;;{sid})");
    let sddl_w = to_wide_null(&sddl);
    let path_w = to_wide_null(&dir_path.to_string_lossy());

    unsafe {
        let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl_w.as_ptr(),
            SDDL_REVISION_1,
            &mut sd,
            std::ptr::null_mut(),
        ) == 0
            || sd.is_null()
        {
            return Err(
                "Không khởi tạo được Security Descriptor hạn chế quyền cho thư mục tạm Wi-Fi."
                    .to_string(),
            );
        }

        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        };
        let ok = CreateDirectoryW(path_w.as_ptr(), &sa);
        LocalFree(sd as HLOCAL);
        if ok == 0 {
            let err = std::io::Error::last_os_error();
            return Err(format!(
                "Không tạo được thư mục tạm có quyền hạn chế trên máy nguồn ({}): {err}",
                dir_path.display()
            ));
        }

        // Verify DACL is actually protected and owner-scoped (NTFS enforces; e.g. FAT32 won't enforce DACLs)
        let mut dacl: *mut ACL = std::ptr::null_mut();
        let mut verify_sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let sec_res = GetNamedSecurityInfoW(
            path_w.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut dacl,
            std::ptr::null_mut(),
            &mut verify_sd,
        );
        if sec_res != 0 || verify_sd.is_null() || dacl.is_null() {
            if !verify_sd.is_null() {
                LocalFree(verify_sd as HLOCAL);
            }
            let _ = fs::remove_dir_all(dir_path);
            return Err(
                "Hệ thống tệp vùng tạm không hỗ trợ xác minh DACL hạn chế quyền; đã dừng xuất hồ sơ Wi-Fi."
                    .to_string(),
            );
        }

        let mut ctrl: SECURITY_DESCRIPTOR_CONTROL = 0;
        let mut rev: u32 = 0;
        let ok_ctrl = GetSecurityDescriptorControl(verify_sd, &mut ctrl, &mut rev);
        let mut acl_info: ACL_SIZE_INFORMATION = std::mem::zeroed();
        let ok_acl = GetAclInformation(
            dacl,
            (&mut acl_info as *mut ACL_SIZE_INFORMATION).cast(),
            std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        );
        LocalFree(verify_sd as HLOCAL);

        if ok_ctrl == 0 || (ctrl & SE_DACL_PROTECTED) == 0 || ok_acl == 0 || acl_info.AceCount != 1
        {
            let _ = fs::remove_dir_all(dir_path);
            return Err(
                "Thư mục tạm Wi-Fi chưa đạt điều kiện DACL riêng biệt (1 ACE bảo vệ); đã dừng xuất để tránh lộ mật khẩu."
                    .to_string(),
            );
        }
    }

    Ok(())
}

#[cfg(windows)]
fn sid_ptr_to_string_windows(psid: windows_sys::Win32::Security::PSID) -> Result<String, String> {
    use windows_sys::Win32::Foundation::{LocalFree, HLOCAL};
    use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows_sys::Win32::Security::IsValidSid;

    if psid.is_null() || unsafe { IsValidSid(psid) } == 0 {
        return Err("SID không hợp lệ.".to_string());
    }
    let mut str_ptr: *mut u16 = std::ptr::null_mut();
    if unsafe { ConvertSidToStringSidW(psid, &mut str_ptr) } == 0 || str_ptr.is_null() {
        return Err("Không chuyển đổi được SID sang chuỗi SDDL.".to_string());
    }
    let mut len = 0usize;
    unsafe {
        while *str_ptr.add(len) != 0 {
            len += 1;
        }
        let sid_str = String::from_utf16_lossy(std::slice::from_raw_parts(str_ptr, len));
        LocalFree(str_ptr as HLOCAL);
        Ok(sid_str)
    }
}

#[cfg(windows)]
fn is_user_account_sid(sid: &str) -> bool {
    sid.starts_with("S-1-5-21-") || sid.starts_with("S-1-12-1-")
}

#[cfg(windows)]
fn path_owner_sid_string_windows(path: &Path) -> Result<String, String> {
    use windows_sys::Win32::Foundation::{LocalFree, HLOCAL};
    use windows_sys::Win32::Security::Authorization::{GetNamedSecurityInfoW, SE_FILE_OBJECT};
    use windows_sys::Win32::Security::{
        GetSecurityDescriptorOwner, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
    };

    let path_w = to_wide_null(&path.to_string_lossy());
    unsafe {
        let mut owner_sid: PSID = std::ptr::null_mut();
        let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let rc = GetNamedSecurityInfoW(
            path_w.as_ptr(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION,
            &mut owner_sid,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut sd,
        );
        if rc != 0 || sd.is_null() {
            if !sd.is_null() {
                LocalFree(sd as HLOCAL);
            }
            return Err(format!(
                "Không đọc được chủ sở hữu NTFS của {} (mã {rc}).",
                path.display()
            ));
        }
        if owner_sid.is_null() {
            let mut defaulted = 0i32;
            GetSecurityDescriptorOwner(sd, &mut owner_sid, &mut defaulted);
        }
        let res = sid_ptr_to_string_windows(owner_sid);
        LocalFree(sd as HLOCAL);
        res
    }
}

/// Resolves `(target_account_sid, current_process_sid)` on Windows.
/// Uses the real user owner SID of `NTUSER.DAT` or `target_profile_root` when available
/// (supporting WinPE / elevated cross-profile restores), otherwise falls back to current user SID.
#[cfg(windows)]
pub fn resolve_target_ssh_account_sids(
    target_profile_root: &Path,
) -> Result<(String, String), String> {
    let current_sid = current_user_sid_string_windows()?;
    let ntuser = target_profile_root.join("NTUSER.DAT");
    let candidate_owner = if ntuser.is_file() && !is_symlink_or_reparse_point(&ntuser) {
        path_owner_sid_string_windows(&ntuser).ok()
    } else if target_profile_root.exists() && !is_symlink_or_reparse_point(target_profile_root) {
        path_owner_sid_string_windows(target_profile_root).ok()
    } else {
        None
    };

    let target_sid = match candidate_owner {
        Some(owner) if is_user_account_sid(&owner) => owner,
        _ if is_user_account_sid(&current_sid) => current_sid.clone(),
        Some(owner) => owner,
        None => current_sid.clone(),
    };
    Ok((target_sid, current_sid))
}

#[cfg(not(windows))]
pub fn resolve_target_ssh_account_sids(
    _target_profile_root: &Path,
) -> Result<(String, String), String> {
    Ok(("user".to_string(), "user".to_string()))
}

#[cfg(windows)]
fn create_restricted_ssh_temp_file_windows(
    tmp_path: &Path,
    target_sid: &str,
    current_sid: &str,
) -> Result<fs::File, String> {
    use std::os::windows::io::FromRawHandle;
    use windows_sys::Win32::Foundation::{LocalFree, GENERIC_WRITE, HLOCAL, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows_sys::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_NONE,
    };

    let sddl = if target_sid.eq_ignore_ascii_case(current_sid) {
        format!("D:P(A;;GA;;;{target_sid})")
    } else {
        format!("D:P(A;;GA;;;{current_sid})(A;;GA;;;{target_sid})")
    };
    let sddl_w = to_wide_null(&sddl);
    let path_w = to_wide_null(&tmp_path.to_string_lossy());

    unsafe {
        let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl_w.as_ptr(),
            SDDL_REVISION_1,
            &mut sd,
            std::ptr::null_mut(),
        ) == 0
            || sd.is_null()
        {
            return Err(
                "Không khởi tạo được Security Descriptor hạn chế quyền cho tệp tạm SSH."
                    .to_string(),
            );
        }

        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd,
            bInheritHandle: 0,
        };
        let handle = CreateFileW(
            path_w.as_ptr(),
            GENERIC_WRITE,
            FILE_SHARE_NONE,
            &sa,
            CREATE_NEW,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        LocalFree(sd as HLOCAL);
        if handle == INVALID_HANDLE_VALUE {
            let err = std::io::Error::last_os_error();
            return Err(format!(
                "Không tạo được tệp tạm SSH có quyền hạn chế tại {}: {err}",
                tmp_path.display()
            ));
        }

        let file = fs::File::from_raw_handle(handle as _);
        if is_symlink_or_reparse_point(tmp_path) {
            drop(file);
            let _ = fs::remove_file(tmp_path);
            return Err(format!(
                "Từ chối tệp tạm SSH là symlink/reparse point: {}",
                tmp_path.display()
            ));
        }
        Ok(file)
    }
}

#[cfg(windows)]
fn set_ssh_file_owner_and_single_dacl_windows(
    path: &Path,
    target_sid: &str,
    set_owner: bool,
) -> Result<(), String> {
    use windows_sys::Win32::Foundation::{LocalFree, HLOCAL};
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, ConvertStringSidToSidW,
        SetNamedSecurityInfoW, SDDL_REVISION_1, SE_FILE_OBJECT,
    };
    use windows_sys::Win32::Security::{
        GetSecurityDescriptorDacl, ACL, DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION,
        PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
    };

    let sddl = format!("D:P(A;;GA;;;{target_sid})");
    let sddl_w = to_wide_null(&sddl);
    let sid_w = to_wide_null(target_sid);
    let path_w = to_wide_null(&path.to_string_lossy());

    unsafe {
        let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl_w.as_ptr(),
            SDDL_REVISION_1,
            &mut sd,
            std::ptr::null_mut(),
        ) == 0
            || sd.is_null()
        {
            return Err("Không tạo được DACL riêng cho tài khoản đích SSH.".to_string());
        }

        let mut dacl_present = 0i32;
        let mut dacl: *mut ACL = std::ptr::null_mut();
        let mut dacl_defaulted = 0i32;
        if GetSecurityDescriptorDacl(sd, &mut dacl_present, &mut dacl, &mut dacl_defaulted) == 0
            || dacl_present == 0
            || dacl.is_null()
        {
            LocalFree(sd as HLOCAL);
            return Err("Không trích xuất được DACL bảo vệ cho tệp SSH.".to_string());
        }

        let mut target_psid: PSID = std::ptr::null_mut();
        let rc = if set_owner {
            if ConvertStringSidToSidW(sid_w.as_ptr(), &mut target_psid) == 0
                || target_psid.is_null()
            {
                LocalFree(sd as HLOCAL);
                return Err(format!("SID tài khoản đích không hợp lệ: {target_sid}"));
            }
            SetNamedSecurityInfoW(
                path_w.as_ptr(),
                SE_FILE_OBJECT,
                OWNER_SECURITY_INFORMATION
                    | DACL_SECURITY_INFORMATION
                    | PROTECTED_DACL_SECURITY_INFORMATION,
                target_psid,
                std::ptr::null_mut(),
                dacl,
                std::ptr::null_mut(),
            )
        } else {
            SetNamedSecurityInfoW(
                path_w.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                dacl,
                std::ptr::null_mut(),
            )
        };

        if !target_psid.is_null() {
            LocalFree(target_psid as HLOCAL);
        }
        LocalFree(sd as HLOCAL);

        if rc != 0 {
            return Err(format!(
                "Không áp đặt được quyền chỉ dành cho tài khoản đích trên {} (mã Win32 {rc}).",
                path.display()
            ));
        }
    }
    Ok(())
}

/// Verifies that `path` has `SE_DACL_PROTECTED` enabled and its DACL grants access
/// exclusively to the expected allowed SIDs (typically 1 SID: the target account).
#[cfg(windows)]
pub fn verify_ssh_file_dacl_allowed_sids(
    path: &Path,
    allowed_sids: &[&str],
) -> Result<Vec<String>, String> {
    use windows_sys::Win32::Foundation::{LocalFree, HLOCAL};
    use windows_sys::Win32::Security::Authorization::{GetNamedSecurityInfoW, SE_FILE_OBJECT};
    use windows_sys::Win32::Security::{
        AclSizeInformation, GetAce, GetAclInformation, GetSecurityDescriptorControl,
        ACCESS_ALLOWED_ACE, ACL, ACL_SIZE_INFORMATION, DACL_SECURITY_INFORMATION,
        PSECURITY_DESCRIPTOR, PSID, SECURITY_DESCRIPTOR_CONTROL, SE_DACL_PROTECTED,
    };

    const ACCESS_ALLOWED_ACE_TYPE_U8: u8 = 0;

    let path_w = to_wide_null(&path.to_string_lossy());
    unsafe {
        let mut dacl: *mut ACL = std::ptr::null_mut();
        let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let rc = GetNamedSecurityInfoW(
            path_w.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut dacl,
            std::ptr::null_mut(),
            &mut sd,
        );
        if rc != 0 || sd.is_null() || dacl.is_null() {
            if !sd.is_null() {
                LocalFree(sd as HLOCAL);
            }
            return Err(format!(
                "Không xác minh được DACL hạn chế quyền cho tệp SSH {} (mã {rc}).",
                path.display()
            ));
        }

        let mut ctrl: SECURITY_DESCRIPTOR_CONTROL = 0;
        let mut rev: u32 = 0;
        let ok_ctrl = GetSecurityDescriptorControl(sd, &mut ctrl, &mut rev);
        let mut acl_info: ACL_SIZE_INFORMATION = std::mem::zeroed();
        let ok_acl = GetAclInformation(
            dacl,
            (&mut acl_info as *mut ACL_SIZE_INFORMATION).cast(),
            std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        );
        if ok_ctrl == 0 || (ctrl & SE_DACL_PROTECTED) == 0 || ok_acl == 0 || acl_info.AceCount == 0
        {
            LocalFree(sd as HLOCAL);
            return Err(format!(
                "Tệp SSH {} chưa tắt kế thừa quyền (SE_DACL_PROTECTED) hoặc DACL rỗng.",
                path.display()
            ));
        }

        let mut found_sids = Vec::with_capacity(acl_info.AceCount as usize);
        for idx in 0..acl_info.AceCount {
            let mut ace_raw: *mut core::ffi::c_void = std::ptr::null_mut();
            if GetAce(dacl, idx, &mut ace_raw) == 0 || ace_raw.is_null() {
                LocalFree(sd as HLOCAL);
                return Err(format!(
                    "Không đọc được ACE #{idx} trong DACL của tệp SSH {}.",
                    path.display()
                ));
            }
            let ace = &*(ace_raw as *const ACCESS_ALLOWED_ACE);
            if ace.Header.AceType != ACCESS_ALLOWED_ACE_TYPE_U8 {
                LocalFree(sd as HLOCAL);
                return Err(format!(
                    "DACL của tệp SSH {} chứa loại ACE không mong đợi ({}).",
                    path.display(),
                    ace.Header.AceType
                ));
            }
            let sid_ptr = (&raw const ace.SidStart) as PSID;
            match sid_ptr_to_string_windows(sid_ptr) {
                Ok(sid_str) => {
                    if !allowed_sids
                        .iter()
                        .any(|exp| exp.eq_ignore_ascii_case(&sid_str))
                    {
                        LocalFree(sd as HLOCAL);
                        return Err(format!(
                            "Tệp SSH {} cấp quyền cho SID ngoài tài khoản đích: {sid_str}",
                            path.display()
                        ));
                    }
                    found_sids.push(sid_str);
                }
                Err(e) => {
                    LocalFree(sd as HLOCAL);
                    return Err(e);
                }
            }
        }
        LocalFree(sd as HLOCAL);

        if found_sids.len() > allowed_sids.len() {
            return Err(format!(
                "Số lượng ACE trên tệp SSH {} vượt mức cho phép ({} > {}).",
                path.display(),
                found_sids.len(),
                allowed_sids.len()
            ));
        }
        Ok(found_sids)
    }
}

#[cfg(windows)]
pub fn verify_ssh_file_owner_only_dacl(path: &Path, expected_sid: &str) -> Result<String, String> {
    let sids = verify_ssh_file_dacl_allowed_sids(path, &[expected_sid])?;
    if sids.len() != 1 {
        return Err(format!(
            "Tệp SSH {} phải có đúng 1 ACE cho tài khoản đích {} (hiện có {}).",
            path.display(),
            expected_sid,
            sids.len()
        ));
    }
    Ok(sids[0].clone())
}

#[cfg(not(windows))]
pub fn verify_ssh_file_owner_only_dacl(_path: &Path, expected_sid: &str) -> Result<String, String> {
    Ok(expected_sid.to_string())
}

fn unique_ssh_temp_path(ssh_dir: &Path) -> Result<PathBuf, String> {
    let mut rnd = [0u8; 6];
    getrandom::getrandom(&mut rnd)
        .map_err(|e| format!("Lỗi sinh tên tệp tạm SSH ngẫu nhiên: {e}"))?;
    Ok(ssh_dir.join(format!(
        ".fastrestore-ssh-tmp-{}-{}",
        std::process::id(),
        hex::encode(rnd)
    )))
}

fn unique_ssh_backup_path(ssh_dir: &Path, file_name: &str, stamp: &str) -> PathBuf {
    let primary = ssh_dir.join(format!("{file_name}.bak.{stamp}"));
    if fs::symlink_metadata(&primary).is_err() {
        return primary;
    }
    for n in 1..1000u32 {
        let cand = ssh_dir.join(format!("{file_name}.bak.{stamp}.{n}"));
        if fs::symlink_metadata(&cand).is_err() {
            return cand;
        }
    }
    ssh_dir.join(format!("{file_name}.bak.{stamp}.{}", std::process::id()))
}

/// Restores one SSH file into `ssh_dir` by:
/// 1) writing to a new temp file restricted to the target account (before touching `dst`),
/// 2) backing up existing `dst` to `.bak` and atomically replacing `dst`,
/// 3) verifying/finalizing target-only DACL on `dst`, rolling `.bak` back on any error.
pub fn restore_single_ssh_file_with_ops<W, S>(
    target_profile_root: &Path,
    ssh_dir: &Path,
    file_name: &str,
    bytes: &[u8],
    stamp: &str,
    writer: W,
    swapper: S,
) -> Result<(PathBuf, Option<PathBuf>), String>
where
    W: FnOnce(&mut fs::File, &[u8]) -> Result<(), String>,
    S: FnOnce(&Path, &Path) -> Result<(), String>,
{
    let segs = parse_safe_relative_segments(file_name)?;
    if segs.len() != 1 {
        return Err(format!("Tên tệp SSH không hợp lệ: {file_name}"));
    }
    let clean_name = &segs[0];
    let dst = ssh_dir.join(clean_name);
    if fs::symlink_metadata(&dst).is_ok() && is_symlink_or_reparse_point(&dst) {
        return Err(format!(
            "Từ chối ghi đè qua symlink/junction tại {}",
            dst.display()
        ));
    }

    let (target_sid, current_sid) = resolve_target_ssh_account_sids(target_profile_root)?;
    let tmp_path = unique_ssh_temp_path(ssh_dir)?;

    #[cfg(windows)]
    let mut tmp_file =
        create_restricted_ssh_temp_file_windows(&tmp_path, &target_sid, &current_sid)?;
    #[cfg(not(windows))]
    let mut tmp_file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp_path)
        .map_err(|e| format!("Không tạo được tệp tạm SSH {}: {e}", tmp_path.display()))?;

    #[cfg(windows)]
    {
        let stage_check = if target_sid.eq_ignore_ascii_case(&current_sid) {
            verify_ssh_file_owner_only_dacl(&tmp_path, &target_sid).map(|_| ())
        } else {
            verify_ssh_file_dacl_allowed_sids(&tmp_path, &[&current_sid, &target_sid]).map(|_| ())
        };
        if let Err(err) = stage_check {
            drop(tmp_file);
            wipe_file_zero_and_remove(&tmp_path);
            return Err(err);
        }
    }

    let write_res = (|| -> Result<(), String> {
        writer(&mut tmp_file, bytes)?;
        tmp_file
            .flush()
            .map_err(|e| format!("Lỗi flush dữ liệu tạm SSH: {e}"))?;
        tmp_file
            .sync_all()
            .map_err(|e| format!("Lỗi sync_all dữ liệu tạm SSH: {e}"))?;
        Ok(())
    })();
    drop(tmp_file);

    if let Err(err) = write_res {
        wipe_file_zero_and_remove(&tmp_path);
        return Err(format!(
            "Ghi tệp tạm SSH cho '{file_name}' thất bại (tệp đích giữ nguyên): {err}"
        ));
    }

    let bak_opt = if fs::symlink_metadata(&dst).is_ok() {
        let bak = unique_ssh_backup_path(ssh_dir, clean_name, stamp);
        if let Err(e) = fs::rename(&dst, &bak) {
            wipe_file_zero_and_remove(&tmp_path);
            return Err(format!(
                "Không sao lưu tệp SSH cũ thành .bak ({}): {e}",
                bak.display()
            ));
        }
        Some(bak)
    } else {
        None
    };

    if let Err(swap_err) = swapper(&tmp_path, &dst) {
        wipe_file_zero_and_remove(&tmp_path);
        if let Some(ref bak) = bak_opt {
            let rb_msg = match fs::rename(bak, &dst) {
                Ok(()) => format!("đã tự động hoàn tác bản cũ từ {}", bak.display()),
                Err(rb_err) => format!(
                    "CẢNH BÁO: không thể hoàn tác bản cũ từ {} ({rb_err})",
                    bak.display()
                ),
            };
            return Err(format!(
                "Thay thế tệp SSH tới {} thất bại ({swap_err}); {rb_msg}",
                dst.display()
            ));
        }
        return Err(format!(
            "Không thể di chuyển tệp tạm SSH vào {}: {swap_err}",
            dst.display()
        ));
    }

    #[cfg(windows)]
    {
        let post_res = (|| -> Result<(), String> {
            let need_set_owner = path_owner_sid_string_windows(&dst)
                .map(|o| !o.eq_ignore_ascii_case(&target_sid))
                .unwrap_or(true);
            if !target_sid.eq_ignore_ascii_case(&current_sid) {
                set_ssh_file_owner_and_single_dacl_windows(&dst, &target_sid, true)?;
            } else if need_set_owner {
                // Non-fatal if caller lacks SeRestorePrivilege; DACL below still restricts to target_sid only
                let _ = set_ssh_file_owner_and_single_dacl_windows(&dst, &target_sid, true);
            }
            verify_ssh_file_owner_only_dacl(&dst, &target_sid)?;
            Ok(())
        })();

        if let Err(post_err) = post_res {
            wipe_file_zero_and_remove(&dst);
            if let Some(ref bak) = bak_opt {
                let _ = fs::rename(bak, &dst);
            }
            return Err(format!(
                "Xác minh quyền khóa SSH sau khi thay thế thất bại ({post_err}); đã hoàn tác tệp cũ."
            ));
        }
    }

    Ok((dst, bak_opt))
}

fn canonical_vault_aad(
    format: &str,
    schema_version: u32,
    kdf: &VaultKdfParams,
    cipher: &VaultCipherInfo,
    meta: &VaultPublicMeta,
) -> String {
    format!(
        "{format}|v={schema_version}|kdf={}:{}|m={}|t={}|p={}|salt={}|cipher={}|nonce={}|at={}|w={}|s={}",
        kdf.algorithm,
        kdf.version,
        kdf.memory_kib,
        kdf.iterations,
        kdf.parallelism,
        kdf.salt_hex,
        cipher.algorithm,
        cipher.nonce_hex,
        meta.created_at,
        meta.wifi_count,
        meta.ssh_count
    )
}

fn derive_argon2id_key(
    password: &str,
    kdf: &VaultKdfParams,
) -> Result<Zeroizing<[u8; 32]>, String> {
    if password.is_empty() {
        return Err("Mật khẩu mở/tạo gói bảo mật không được để trống.".to_string());
    }
    if kdf.algorithm != "Argon2id" || kdf.version != 19 {
        return Err(format!(
            "Thuật toán KDF không được hỗ trợ: {} v{}",
            kdf.algorithm, kdf.version
        ));
    }
    if !(8192..=524_288).contains(&kdf.memory_kib)
        || !(1..=16).contains(&kdf.iterations)
        || !(1..=8).contains(&kdf.parallelism)
    {
        return Err("Tham số Argon2id nằm ngoài ngưỡng an toàn cho phép.".to_string());
    }
    let salt =
        hex::decode(&kdf.salt_hex).map_err(|_| "Salt hex trong gói không hợp lệ.".to_string())?;
    if salt.len() < 16 {
        return Err("Salt quá ngắn.".to_string());
    }
    let params = Params::new(kdf.memory_kib, kdf.iterations, kdf.parallelism, Some(32))
        .map_err(|e| format!("Tham số Argon2id không hợp lệ: {e}"))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; 32]);
    argon2
        .hash_password_into(password.as_bytes(), &salt, &mut *key)
        .map_err(|e| format!("Lỗi dẫn xuất khóa Argon2id: {e}"))?;
    Ok(key)
}

pub fn encrypt_vault_payload_with_params(
    payload: &VaultPayload,
    password: &str,
    memory_kib: u32,
    iterations: u32,
    parallelism: u32,
) -> Result<EncryptedVaultEnvelope, String> {
    let mut salt = [0u8; 16];
    getrandom::getrandom(&mut salt).map_err(|e| format!("Lỗi sinh salt ngẫu nhiên: {e}"))?;
    let mut nonce_bytes = [0u8; 12];
    getrandom::getrandom(&mut nonce_bytes)
        .map_err(|e| format!("Lỗi sinh nonce ngẫu nhiên: {e}"))?;

    let kdf = VaultKdfParams {
        algorithm: "Argon2id".to_string(),
        version: 19,
        memory_kib,
        iterations,
        parallelism,
        salt_hex: hex::encode(salt),
    };
    let cipher_info = VaultCipherInfo {
        algorithm: "AES-256-GCM".to_string(),
        nonce_hex: hex::encode(nonce_bytes),
    };
    let summary_meta = VaultPublicMeta {
        created_at: payload.created_at.clone(),
        wifi_count: payload.wifi_profiles.len(),
        ssh_count: payload.ssh_files.len(),
    };

    let key = derive_argon2id_key(password, &kdf)?;
    let cipher = Aes256Gcm::new_from_slice(&*key)
        .map_err(|e| format!("Không khởi tạo được AES-256-GCM: {e}"))?;
    let aad = canonical_vault_aad(
        VAULT_FORMAT_ID,
        VAULT_SCHEMA_VERSION,
        &kdf,
        &cipher_info,
        &summary_meta,
    );

    let plaintext = Zeroizing::new(
        serde_json::to_vec(payload).map_err(|e| format!("Lỗi đóng gói dữ liệu vault: {e}"))?,
    );
    let ct = cipher
        .encrypt(
            Nonce::from_slice(&nonce_bytes),
            Payload {
                msg: plaintext.as_slice(),
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| "Mã hóa AES-256-GCM thất bại.".to_string())?;

    Ok(EncryptedVaultEnvelope {
        format: VAULT_FORMAT_ID.to_string(),
        schema_version: VAULT_SCHEMA_VERSION,
        kdf,
        cipher: cipher_info,
        summary_meta,
        ciphertext_hex: hex::encode(ct),
    })
}

pub fn decrypt_vault_envelope(
    envelope: &EncryptedVaultEnvelope,
    password: &str,
) -> Result<VaultPayload, String> {
    if envelope.format != VAULT_FORMAT_ID || envelope.schema_version != VAULT_SCHEMA_VERSION {
        return Err(format!(
            "Định dạng gói mã hóa không hợp lệ hoặc không hỗ trợ: {} v{}",
            envelope.format, envelope.schema_version
        ));
    }
    if envelope.cipher.algorithm != "AES-256-GCM" {
        return Err(format!(
            "Thuật toán mã hóa không hỗ trợ: {}",
            envelope.cipher.algorithm
        ));
    }
    let nonce_bytes = hex::decode(&envelope.cipher.nonce_hex)
        .map_err(|_| "Nonce hex trong gói không hợp lệ.".to_string())?;
    if nonce_bytes.len() != 12 {
        return Err("Độ dài nonce AES-GCM không hợp lệ (cần 12 byte).".to_string());
    }
    let ct = hex::decode(&envelope.ciphertext_hex)
        .map_err(|_| "Dữ liệu mã hóa hex không hợp lệ.".to_string())?;

    let key = derive_argon2id_key(password, &envelope.kdf)?;
    let cipher = Aes256Gcm::new_from_slice(&*key)
        .map_err(|e| format!("Không khởi tạo được AES-256-GCM: {e}"))?;
    let aad = canonical_vault_aad(
        &envelope.format,
        envelope.schema_version,
        &envelope.kdf,
        &envelope.cipher,
        &envelope.summary_meta,
    );

    let pt = Zeroizing::new(
        cipher
            .decrypt(
                Nonce::from_slice(&nonce_bytes),
                Payload {
                    msg: &ct,
                    aad: aad.as_bytes(),
                },
            )
            .map_err(|_| {
                "Sai mật khẩu hoặc gói mã hóa đã bị chỉnh sửa/hỏng (xác thực AES-256-GCM thất bại)."
                    .to_string()
            })?,
    );

    let payload: VaultPayload = serde_json::from_slice(pt.as_slice()).map_err(|_| {
        "Sai mật khẩu hoặc cấu trúc dữ liệu bên trong gói mã hóa bị hỏng.".to_string()
    })?;
    if payload.wifi_profiles.len() != envelope.summary_meta.wifi_count
        || payload.ssh_files.len() != envelope.summary_meta.ssh_count
    {
        return Err("Siêu dữ liệu gói mã hóa không khớp nội dung giải mã.".to_string());
    }
    Ok(payload)
}

#[cfg(windows)]
fn export_single_wifi_xml_in_restricted_dir(
    profile: &WifiProfileCandidate,
    tmp_dir: &RestrictedWlanTempDir,
) -> Result<WifiVaultEntry, String> {
    tmp_dir.wipe_contents();
    let out = command_hidden("netsh")
        .args([
            "wlan",
            "export",
            "profile",
            &format!("name={}", profile.profile_name),
            &format!("folder={}", tmp_dir.path().to_string_lossy()),
            "key=clear",
        ])
        .output()
        .map_err(|e| format!("Không chạy được netsh wlan export profile: {e}"))?;

    if !out.status.success() {
        tmp_dir.wipe_contents();
        return Err(
            "Không xuất được một hồ sơ Wi-Fi đã chọn (kiểm tra trạng thái dịch vụ WLAN hoặc quyền)."
                .to_string(),
        );
    }

    let mut xml_found: Option<String> = None;
    if let Ok(entries) = fs::read_dir(tmp_dir.path()) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file()
                && p.extension()
                    .and_then(|s| s.to_str())
                    .map(|e| e.eq_ignore_ascii_case("xml"))
                    .unwrap_or(false)
            {
                if let Ok(mut content) = fs::read_to_string(&p) {
                    xml_found = Some(content.clone());
                    content.zeroize();
                    break;
                }
            }
        }
    }
    tmp_dir.wipe_contents();

    let xml_content = xml_found
        .ok_or_else(|| "netsh không tạo tệp XML trong thư mục tạm hạn chế.".to_string())?;
    Ok(WifiVaultEntry {
        profile_name: profile.profile_name.clone(),
        interface_name: profile.interface_name.clone(),
        xml_content,
    })
}

pub fn create_encrypted_vault_package(
    selected_wifi: &[WifiProfileCandidate],
    selected_ssh: &[SshFileCandidate],
    output_vault_path: &Path,
    password: &str,
    local_temp_base_override: Option<&Path>,
    cancel_flag: Option<&AtomicBool>,
    logger: &AppLogger,
) -> Result<VaultCreateResult, String> {
    if selected_wifi.is_empty() && selected_ssh.is_empty() {
        return Err("Chưa chọn hồ sơ Wi-Fi hoặc tệp SSH nào để tạo gói mã hóa.".to_string());
    }
    if password.is_empty() {
        return Err("Hãy nhập mật khẩu để mã hóa gói Wi-Fi / SSH.".to_string());
    }
    if cancel_flag
        .map(|f| f.load(Ordering::Relaxed))
        .unwrap_or(false)
    {
        return Err("Người dùng đã hủy tạo gói mã hóa.".to_string());
    }

    let parent = output_vault_path
        .parent()
        .ok_or_else(|| "Đường dẫn tệp gói mã hóa không hợp lệ.".to_string())?;
    if fs::symlink_metadata(parent).is_ok() && is_symlink_or_reparse_point(parent) {
        return Err(format!(
            "Từ chối ghi gói mã hóa qua thư mục symlink/junction: {}",
            parent.display()
        ));
    }
    fs::create_dir_all(parent)
        .map_err(|e| format!("Không tạo được thư mục chứa gói mã hóa: {e}"))?;

    let mut warnings = Vec::new();
    let mut wifi_entries = Vec::new();

    if !selected_wifi.is_empty() {
        let tmp_guard = if let Some(base) = local_temp_base_override {
            RestrictedWlanTempDir::create_under(base)?
        } else {
            RestrictedWlanTempDir::create_default_local()?
        };

        #[cfg(windows)]
        {
            for prof in selected_wifi {
                if cancel_flag
                    .map(|f| f.load(Ordering::Relaxed))
                    .unwrap_or(false)
                {
                    drop(tmp_guard);
                    return Err("Đã hủy lượt xuất hồ sơ Wi-Fi và dọn sạch tệp tạm.".to_string());
                }
                match export_single_wifi_xml_in_restricted_dir(prof, &tmp_guard) {
                    Ok(entry) => wifi_entries.push(entry),
                    Err(e) => {
                        warnings.push(e);
                    }
                }
            }
        }
        #[cfg(not(windows))]
        {
            let _ = tmp_guard;
            warnings.push("Xuất netsh wlan chỉ hỗ trợ trên Windows.".to_string());
        }
    }

    if cancel_flag
        .map(|f| f.load(Ordering::Relaxed))
        .unwrap_or(false)
    {
        return Err("Đã hủy trước khi mã hóa và ghi ra USB.".to_string());
    }

    let mut ssh_entries = Vec::new();
    for ssh in selected_ssh {
        let src = Path::new(&ssh.full_path);
        if is_symlink_or_reparse_point(src) {
            warnings.push("Đã bỏ qua một tệp SSH vì là symlink/reparse point.".to_string());
            continue;
        }
        let segs = parse_safe_relative_segments(&ssh.file_name)?;
        if segs.len() != 1 {
            return Err("Tên tệp SSH không hợp lệ.".to_string());
        }
        let bytes = Zeroizing::new(
            fs::read(src).map_err(|e| format!("Không đọc được một tệp SSH đã chọn: {e}"))?,
        );
        ssh_entries.push(SshVaultEntry {
            file_name: ssh.file_name.clone(),
            rel_path: format!(".ssh/{}", ssh.file_name),
            content_hex: hex::encode(&*bytes),
            is_private_key: ssh.is_private_key,
        });
    }

    if wifi_entries.is_empty() && ssh_entries.is_empty() {
        return Err(
            "Không có hồ sơ Wi-Fi hoặc tệp SSH nào xuất thành công để tạo gói mã hóa.".to_string(),
        );
    }

    let payload = VaultPayload {
        created_at: Local::now().to_rfc3339(),
        wifi_profiles: wifi_entries,
        ssh_files: ssh_entries,
    };

    let envelope = encrypt_vault_payload_with_params(
        &payload,
        password,
        VAULT_DEFAULT_MEM_KIB,
        VAULT_DEFAULT_ITERATIONS,
        VAULT_DEFAULT_PARALLELISM,
    )?;

    let out_json = serde_json::to_string_pretty(&envelope)
        .map_err(|e| format!("Lỗi tuần tự hóa gói mã hóa: {e}"))?;
    let stage = parent.join(format!(
        ".{}.tmp-{}",
        VAULT_DEFAULT_FILE_NAME,
        std::process::id()
    ));
    fs::write(&stage, out_json).map_err(|e| {
        let _ = fs::remove_file(&stage);
        format!("Không ghi được gói mã hóa ra đích: {e}")
    })?;
    if output_vault_path.exists() {
        let _ = fs::remove_file(output_vault_path);
    }
    fs::rename(&stage, output_vault_path).map_err(|e| {
        let _ = fs::remove_file(&stage);
        format!("Không hoàn tất đổi tên tệp gói mã hóa tại đích: {e}")
    })?;

    // IMPORTANT: Never log passwords, derived keys, SSIDs, private key paths, or profile contents
    logger.info(format!(
        "Đã tạo gói mã hóa bảo mật (Argon2id + AES-256-GCM): {} hồ sơ Wi-Fi, {} tệp SSH -> {}",
        payload.wifi_profiles.len(),
        payload.ssh_files.len(),
        output_vault_path.display()
    ));

    Ok(VaultCreateResult {
        vault_path: output_vault_path.to_string_lossy().to_string(),
        wifi_count: payload.wifi_profiles.len(),
        ssh_count: payload.ssh_files.len(),
        warnings,
    })
}

pub fn load_and_decrypt_vault(vault_path: &Path, password: &str) -> Result<VaultPayload, String> {
    let raw = fs::read_to_string(vault_path)
        .map_err(|e| format!("Không đọc được gói mã hóa {}: {e}", vault_path.display()))?;
    let envelope: EncryptedVaultEnvelope = serde_json::from_str(&raw)
        .map_err(|_| "Tệp gói mã hóa không đúng định dạng JSON hợp lệ.".to_string())?;
    decrypt_vault_envelope(&envelope, password)
}

pub fn restore_vault_payload_to_target(
    payload: &VaultPayload,
    target_profile_root: &Path,
    restore_ssh: bool,
    import_wifi: bool,
    is_winpe: bool,
    local_temp_base_override: Option<&Path>,
    logger: &AppLogger,
) -> Result<VaultRestoreResult, String> {
    let mut messages = Vec::new();
    let mut ssh_restored = 0usize;
    let mut wifi_imported = 0usize;

    if restore_ssh && !payload.ssh_files.is_empty() {
        if !target_profile_root.exists() {
            fs::create_dir_all(target_profile_root)
                .map_err(|e| format!("Không tạo được thư mục hồ sơ đích: {e}"))?;
        }
        let ssh_dir = resolve_relative_to_manifest(target_profile_root, ".ssh")?;
        if is_symlink_or_reparse_point(&ssh_dir) {
            return Err("Từ chối ghi vào thư mục .ssh là symlink/junction.".to_string());
        }
        fs::create_dir_all(&ssh_dir)
            .map_err(|e| format!("Không tạo được thư mục .ssh đích: {e}"))?;

        let stamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
        for f in &payload.ssh_files {
            let segs = parse_safe_relative_segments(&f.file_name)?;
            if segs.len() != 1 {
                messages.push(format!("Bỏ qua tên tệp SSH không hợp lệ: {}", f.file_name));
                continue;
            }
            let dst_check = ssh_dir.join(&segs[0]);
            if fs::symlink_metadata(&dst_check).is_ok() && is_symlink_or_reparse_point(&dst_check) {
                messages.push(format!(
                    "Từ chối ghi đè symlink tại {}",
                    dst_check.display()
                ));
                continue;
            }
            let bytes = Zeroizing::new(
                hex::decode(&f.content_hex)
                    .map_err(|_| format!("Dữ liệu tệp SSH '{}' không hợp lệ.", f.file_name))?,
            );
            let (dst, bak_opt) = restore_single_ssh_file_with_ops(
                target_profile_root,
                &ssh_dir,
                &segs[0],
                bytes.as_slice(),
                &stamp,
                |file, data| {
                    file.write_all(data)
                        .map_err(|e| format!("Lỗi ghi khóa SSH vào tệp tạm: {e}"))
                },
                |from, to| {
                    fs::rename(from, to).map_err(|e| {
                        format!("Lỗi thay thế {} -> {}: {e}", from.display(), to.display())
                    })
                },
            )?;
            let backup_note = bak_opt
                .as_ref()
                .map(|b| format!(" (đã lưu bản cũ: {})", b.display()))
                .unwrap_or_default();
            ssh_restored += 1;
            messages.push(format!(
                "Đã khôi phục SSH '{}' (quyền riêng tư chỉ dành cho tài khoản đích){} -> {}",
                f.file_name,
                backup_note,
                dst.display()
            ));
        }
    }

    if import_wifi && !payload.wifi_profiles.is_empty() {
        if is_winpe {
            messages.push(
                "Đang ở chế độ WinPE: đã giải mã hồ sơ Wi-Fi thành công; vui lòng nạp lại hồ sơ Wi-Fi bằng FastRestore sau khi khởi động vào Windows."
                    .to_string(),
            );
        } else {
            let tmp_guard = if let Some(base) = local_temp_base_override {
                RestrictedWlanTempDir::create_under(base)?
            } else {
                RestrictedWlanTempDir::create_default_local()?
            };
            #[cfg(windows)]
            {
                for w in &payload.wifi_profiles {
                    tmp_guard.wipe_contents();
                    let xml_path = tmp_guard.path().join("profile.xml");
                    fs::write(&xml_path, w.xml_content.as_bytes())
                        .map_err(|e| format!("Không ghi XML Wi-Fi vào vùng tạm để nạp: {e}"))?;
                    let out = command_hidden("netsh")
                        .args([
                            "wlan",
                            "add",
                            "profile",
                            &format!("filename={}", xml_path.to_string_lossy()),
                            "user=all",
                        ])
                        .output();
                    tmp_guard.wipe_contents();
                    match out {
                        Ok(res) if res.status.success() => {
                            wifi_imported += 1;
                            messages.push(format!(
                                "Đã nạp lại hồ sơ Wi-Fi '{}' vào Windows.",
                                w.profile_name
                            ));
                        }
                        Ok(_) => {
                            messages.push(format!(
                                "Không nạp được hồ sơ Wi-Fi '{}' (kiểm tra adapter Wi-Fi hoặc dịch vụ WLAN).",
                                w.profile_name
                            ));
                        }
                        Err(e) => {
                            messages.push(format!("Lỗi chạy netsh wlan add profile: {e}"));
                        }
                    }
                }
            }
            #[cfg(not(windows))]
            {
                let _ = tmp_guard;
            }
        }
    }

    logger.info(format!(
        "Giải mã gói bảo mật thành công: {} Wi-Fi (nạp {}), {} tệp SSH (khôi phục {}).",
        payload.wifi_profiles.len(),
        wifi_imported,
        payload.ssh_files.len(),
        ssh_restored
    ));

    Ok(VaultRestoreResult {
        wifi_total: payload.wifi_profiles.len(),
        ssh_total: payload.ssh_files.len(),
        ssh_restored,
        wifi_imported,
        decrypted_wifi_names: payload
            .wifi_profiles
            .iter()
            .map(|w| w.profile_name.clone())
            .collect(),
        decrypted_ssh_files: payload
            .ssh_files
            .iter()
            .map(|s| s.file_name.clone())
            .collect(),
        messages,
    })
}
