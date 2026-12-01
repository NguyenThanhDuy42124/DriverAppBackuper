use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Component, Path, PathBuf};

pub fn make_relative_path(base_dir: &Path, target_path: &Path) -> String {
    let base_comps: Vec<Component<'_>> = base_dir.components().collect();
    let target_comps: Vec<Component<'_>> = target_path.components().collect();

    let mut common = 0;
    while common < base_comps.len() && common < target_comps.len() {
        let a = base_comps[common].as_os_str().to_string_lossy();
        let b = target_comps[common].as_os_str().to_string_lossy();
        if a.eq_ignore_ascii_case(&b) {
            common += 1;
        } else {
            break;
        }
    }

    if common == 0 {
        return target_path.to_string_lossy().to_string();
    }

    let mut parts = Vec::new();
    for _ in common..base_comps.len() {
        parts.push("..".to_string());
    }
    for comp in &target_comps[common..] {
        parts.push(comp.as_os_str().to_string_lossy().to_string());
    }
    parts.join("/")
}

pub fn is_symlink_or_reparse_point(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
            return true;
        }
    }
    false
}

pub fn path_is_within_case_insensitive(path: &Path, root: &Path) -> bool {
    let mut p_it = path.components();
    for r_comp in root.components() {
        let Some(p_comp) = p_it.next() else {
            return false;
        };
        let a = p_comp.as_os_str().to_string_lossy();
        let b = r_comp.as_os_str().to_string_lossy();
        if !a.eq_ignore_ascii_case(&b) {
            return false;
        }
    }
    true
}

fn path_eq_case_insensitive(a: &Path, b: &Path) -> bool {
    path_is_within_case_insensitive(a, b) && path_is_within_case_insensitive(b, a)
}

pub fn parse_safe_relative_segments(rel_path: &str) -> Result<Vec<String>, String> {
    if rel_path.contains('\0') {
        return Err("Đường dẫn chứa ký tự null không hợp lệ.".to_string());
    }
    let trimmed = rel_path.trim();
    if trimmed.is_empty() {
        return Err("Đường dẫn tương đối rỗng.".to_string());
    }
    if trimmed.starts_with('/') || trimmed.starts_with('\\') || trimmed.contains(':') {
        return Err(format!(
            "Từ chối đường dẫn tuyệt đối, UNC, ổ đĩa hoặc stream: '{rel_path}'"
        ));
    }

    let mut segs = Vec::new();
    for raw_seg in trimmed.split(['/', '\\']) {
        if raw_seg.is_empty() || raw_seg == "." {
            continue;
        }
        if raw_seg == ".." {
            return Err(format!(
                "Từ chối đường dẫn chứa thành phần thoát thư mục '..': '{rel_path}'"
            ));
        }
        if raw_seg
            .chars()
            .any(|c| matches!(c, '<' | '>' | '"' | '|' | '?' | '*' | ':'))
        {
            return Err(format!(
                "Từ chối ký tự đường dẫn không hợp lệ trong '{rel_path}'"
            ));
        }
        segs.push(raw_seg.to_string());
    }

    if segs.is_empty() {
        return Err(format!(
            "Đường dẫn tương đối không trỏ tới mục con hợp lệ: '{rel_path}'"
        ));
    }
    Ok(segs)
}

pub fn resolve_relative_to_manifest(
    manifest_dir: &Path,
    rel_path: &str,
) -> Result<PathBuf, String> {
    let segs = parse_safe_relative_segments(rel_path)?;
    let mut cur = manifest_dir.to_path_buf();

    if fs::symlink_metadata(manifest_dir).is_ok() {
        let canonical_root = fs::canonicalize(manifest_dir).map_err(|e| {
            format!(
                "Không xác thực được thư mục gốc {}: {e}",
                manifest_dir.display()
            )
        })?;
        for seg in &segs {
            cur.push(seg);
            if fs::symlink_metadata(&cur).is_ok() {
                if is_symlink_or_reparse_point(&cur) {
                    return Err(format!(
                        "Từ chối đi qua symlink hoặc junction: {}",
                        cur.display()
                    ));
                }
                let canon_cur = fs::canonicalize(&cur).map_err(|e| {
                    format!("Không chuẩn hóa được đường dẫn con {}: {e}", cur.display())
                })?;
                if !path_is_within_case_insensitive(&canon_cur, &canonical_root) {
                    return Err(format!(
                        "Đường dẫn vượt ra ngoài thư mục cho phép ({}): {}",
                        manifest_dir.display(),
                        cur.display()
                    ));
                }
            }
        }
        Ok(cur)
    } else {
        for seg in &segs {
            cur.push(seg);
        }
        Ok(cur)
    }
}

pub fn verify_existing_path_inside_root(
    candidate: &Path,
    root_dir: &Path,
) -> Result<PathBuf, String> {
    if fs::symlink_metadata(candidate).is_err() {
        return Err(format!("Đường dẫn không tồn tại: {}", candidate.display()));
    }
    if is_symlink_or_reparse_point(candidate) {
        return Err(format!(
            "Từ chối đích là symlink hoặc junction: {}",
            candidate.display()
        ));
    }
    let canon_root = fs::canonicalize(root_dir).map_err(|e| {
        format!(
            "Không xác thực được thư mục gốc {}: {e}",
            root_dir.display()
        )
    })?;
    let canon_cand = fs::canonicalize(candidate)
        .map_err(|e| format!("Không xác thực được đường dẫn {}: {e}", candidate.display()))?;
    if !path_is_within_case_insensitive(&canon_cand, &canon_root) {
        return Err(format!(
            "Đường dẫn nằm ngoài thư mục gốc cho phép ({}): {}",
            root_dir.display(),
            candidate.display()
        ));
    }

    if candidate
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(format!(
            "Từ chối đường dẫn chứa '..': {}",
            candidate.display()
        ));
    }

    if path_is_within_case_insensitive(candidate, root_dir) {
        let mut cursor = Some(candidate);
        let mut steps = 0usize;
        let mut reached_root = false;
        while let Some(p) = cursor {
            if path_eq_case_insensitive(p, root_dir) {
                reached_root = true;
                break;
            }
            if is_symlink_or_reparse_point(p) {
                return Err(format!(
                    "Phát hiện symlink hoặc junction trên đường dẫn: {}",
                    p.display()
                ));
            }
            steps += 1;
            if steps > 128 {
                break;
            }
            cursor = p.parent();
        }
        if !reached_root {
            return Err(format!(
                "Đường dẫn không nằm trực tiếp trong cây {}: {}",
                root_dir.display(),
                candidate.display()
            ));
        }
    }

    Ok(canon_cand)
}

pub fn compute_sha256(file_path: &Path) -> Result<String, String> {
    let file = File::open(file_path).map_err(|e| {
        format!(
            "Không mở được file để tính SHA256 {}: {e}",
            file_path.display()
        )
    })?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let read = reader
            .read(&mut buf)
            .map_err(|e| format!("Lỗi đọc file khi tính SHA256: {e}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}
