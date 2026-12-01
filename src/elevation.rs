use crate::logger::AppLogger;
use crate::models::{ElevatedJob, ElevatedJobResult};
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub fn is_elevated() -> bool {
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn relaunch_as_admin() -> Result<(), String> {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe()
            .map_err(|e| format!("Không xác định được đường dẫn ứng dụng: {e}"))?;
        let exe_str = exe.to_string_lossy().to_string();
        let verb = to_wide_null("runas");
        let file = to_wide_null(&exe_str);
        let result = unsafe {
            windows_sys::Win32::UI::Shell::ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
            )
        };
        if (result as isize) <= 32 {
            return Err("Người dùng đã hủy UAC hoặc không thể mở quyền Quản trị.".to_string());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err("Chỉ hỗ trợ nâng quyền trên Windows.".to_string())
    }
}

pub fn run_elevated_job(job: &ElevatedJob) -> Result<String, String> {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe()
            .map_err(|e| format!("Không xác định được tệp thực thi: {e}"))?;
        let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S_%f").to_string();
        let pid = std::process::id();
        let temp_dir = std::env::temp_dir().join("FastRestoreJobs");
        fs::create_dir_all(&temp_dir)
            .map_err(|e| format!("Không tạo được thư mục tạm cho tác vụ UAC: {e}"))?;

        let job_path = temp_dir.join(format!("job_{pid}_{stamp}.json"));
        let result_path = temp_dir.join(format!("res_{pid}_{stamp}.json"));

        let job_json = serde_json::to_string_pretty(job)
            .map_err(|e| format!("Lỗi tuần tự hóa tác vụ UAC: {e}"))?;
        fs::write(&job_path, job_json)
            .map_err(|e| format!("Không ghi được file tác vụ UAC: {e}"))?;

        let args = format!(
            "--elevated-job \"{}\" --result \"{}\"",
            job_path.display(),
            result_path.display()
        );
        let exe_str = exe.to_string_lossy().to_string();
        let verb_w = to_wide_null("runas");
        let file_w = to_wide_null(&exe_str);
        let args_w = to_wide_null(&args);

        let mut sei: windows_sys::Win32::UI::Shell::SHELLEXECUTEINFOW =
            unsafe { std::mem::zeroed() };
        sei.cbSize = std::mem::size_of::<windows_sys::Win32::UI::Shell::SHELLEXECUTEINFOW>() as u32;
        sei.fMask = windows_sys::Win32::UI::Shell::SEE_MASK_NOCLOSEPROCESS;
        sei.lpVerb = verb_w.as_ptr();
        sei.lpFile = file_w.as_ptr();
        sei.lpParameters = args_w.as_ptr();
        sei.nShow = 0;

        let launched = unsafe { windows_sys::Win32::UI::Shell::ShellExecuteExW(&mut sei) };
        if launched == 0 || sei.hProcess.is_null() {
            let _ = fs::remove_file(&job_path);
            return Err(
                "Không thể nâng quyền Quản trị (người dùng đã từ chối UAC hoặc hệ thống chặn)."
                    .to_string(),
            );
        }

        unsafe {
            windows_sys::Win32::System::Threading::WaitForSingleObject(
                sei.hProcess,
                windows_sys::Win32::System::Threading::INFINITE,
            );
            windows_sys::Win32::Foundation::CloseHandle(sei.hProcess);
        }

        let res_content = fs::read_to_string(&result_path);
        let _ = fs::remove_file(&job_path);
        let _ = fs::remove_file(&result_path);

        let res_str = res_content
            .map_err(|_| "Tiến trình quản trị kết thúc nhưng không trả về kết quả.".to_string())?;
        let parsed: ElevatedJobResult = serde_json::from_str(&res_str)
            .map_err(|e| format!("Kết quả từ tiến trình quản trị không hợp lệ: {e}"))?;

        if parsed.ok {
            parsed
                .payload_json
                .ok_or_else(|| "Thiếu dữ liệu trả về từ tác vụ quản trị.".to_string())
        } else {
            Err(parsed
                .error
                .unwrap_or_else(|| "Tác vụ quản trị thất bại.".to_string()))
        }
    }
    #[cfg(not(windows))]
    {
        let _ = job;
        Err("Chỉ hỗ trợ UAC trên Windows.".to_string())
    }
}

pub fn maybe_execute_elevated_cli(args: &[String]) -> Option<i32> {
    let mut job_path: Option<PathBuf> = None;
    let mut result_path: Option<PathBuf> = None;
    let mut idx = 1;
    while idx < args.len() {
        match args[idx].as_str() {
            "--elevated-job" if idx + 1 < args.len() => {
                job_path = Some(PathBuf::from(&args[idx + 1]));
                idx += 2;
            }
            "--result" if idx + 1 < args.len() => {
                result_path = Some(PathBuf::from(&args[idx + 1]));
                idx += 2;
            }
            _ => idx += 1,
        }
    }

    let (Some(job_file), Some(res_file)) = (job_path, result_path) else {
        return None;
    };

    let outcome = execute_job_file(&job_file);
    let wrapper = match outcome {
        Ok(payload_json) => ElevatedJobResult {
            ok: true,
            error: None,
            payload_json: Some(payload_json),
        },
        Err(err) => ElevatedJobResult {
            ok: false,
            error: Some(err),
            payload_json: None,
        },
    };
    if let Ok(text) = serde_json::to_string_pretty(&wrapper) {
        let _ = fs::write(&res_file, text);
    }
    Some(if wrapper.ok { 0 } else { 1 })
}

fn execute_job_file(job_file: &Path) -> Result<String, String> {
    let raw = fs::read_to_string(job_file)
        .map_err(|e| format!("Không đọc được file job quản trị: {e}"))?;
    let job: ElevatedJob =
        serde_json::from_str(&raw).map_err(|e| format!("Job quản trị sai định dạng: {e}"))?;
    let logger = AppLogger::new(AppLogger::default_log_path());

    match job {
        ElevatedJob::ExportDrivers {
            inf_names,
            output_dir,
            mode,
        } => {
            let res = crate::drivers::export_drivers_direct(
                &inf_names,
                Path::new(&output_dir),
                &mode,
                true,
                &logger,
            )?;
            serde_json::to_string(&res).map_err(|e| e.to_string())
        }
        ElevatedJob::RestoreDrivers { folder_path } => {
            let res =
                crate::drivers::restore_drivers_direct(Path::new(&folder_path), true, &logger)?;
            serde_json::to_string(&res).map_err(|e| e.to_string())
        }
        ElevatedJob::WriteSystemPath {
            entries,
            undo_dir,
            confirmed_system_write,
            preferred_reg_type,
        } => {
            if !confirmed_system_write {
                return Err("Thiếu xác nhận ghi PATH hệ thống.".to_string());
            }
            let res = crate::path_env::apply_system_path_direct(
                &entries,
                Path::new(&undo_dir),
                true,
                preferred_reg_type.as_deref(),
                &logger,
            )?;
            serde_json::to_string(&res).map_err(|e| e.to_string())
        }
        ElevatedJob::DismBackup {
            target_root,
            output_dir,
        } => {
            let res = crate::winpe::dism_export_direct(
                Path::new(&target_root),
                Path::new(&output_dir),
                &logger,
            )?;
            serde_json::to_string(&res).map_err(|e| e.to_string())
        }
        ElevatedJob::DismInject {
            target_root,
            source_dir,
        } => {
            let res = crate::winpe::dism_inject_direct(
                Path::new(&target_root),
                Path::new(&source_dir),
                &logger,
            )?;
            serde_json::to_string(&res).map_err(|e| e.to_string())
        }
        ElevatedJob::OfflineHiveBackup {
            target_root,
            selected_username,
            output_dir,
        } => {
            let res = crate::winpe::backup_offline_hives_direct(
                Path::new(&target_root),
                &selected_username,
                Path::new(&output_dir),
                &logger,
            )?;
            serde_json::to_string(&res).map_err(|e| e.to_string())
        }
    }
}
