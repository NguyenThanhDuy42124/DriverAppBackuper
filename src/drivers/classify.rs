use crate::models::{
    DriverBackupScope, DriverDeviceItem, DriverExportItem, DriverExportPlan, DriverExportStatus,
    DriverPackageEntry, DriverPackageGroup, DriverScanSnapshot,
};
use chrono::DateTime;
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct StoreDriverMeta {
    pub published_name: String,
    pub original_name: String,
    pub provider_name: String,
    pub class_name: String,
    pub class_guid: String,
    pub extension_id: String,
    pub driver_version: String,
    pub driver_date: String,
    pub signer_name: String,
}

pub fn split_driver_date_version(raw: &str) -> (String, String) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (String::new(), String::new());
    }
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    if parts.len() >= 2 && parts[0].contains('/') {
        (parts[0].to_string(), parts[1..].join(" "))
    } else {
        (String::new(), trimmed.to_string())
    }
}

pub fn is_third_party_inf(inf_name: &str) -> bool {
    let lower = inf_name.trim().to_ascii_lowercase();
    lower.starts_with("oem") && lower.ends_with(".inf")
}

pub fn is_network_device(
    class_name: &str,
    device_name: &str,
    hardware_ids: &[String],
    compatible_ids: &[String],
) -> bool {
    if class_name.eq_ignore_ascii_case("Net") {
        return true;
    }

    let id_match = hardware_ids.iter().chain(compatible_ids.iter()).any(|id| {
        let up = id.to_ascii_uppercase();
        up.contains(r"PCI\CC_02")
            || up.contains(r"USB\CLASS_02")
            || up.contains(r"BTH\MS_BTHPAN")
            || up.contains("NDIS")
    });
    if id_match {
        return true;
    }

    let name_lower = device_name.to_ascii_lowercase();
    let net_keywords = [
        "wi-fi",
        "wifi",
        "wireless",
        "wlan",
        "ethernet",
        "gigabit",
        "network controller",
        "network adapter",
        "802.11",
        "lan adapter",
        "realtek pcie gbe",
        "intel(r) wi-fi",
        "mediatek wi-fi",
        "qualcomm atheros",
    ];
    net_keywords.iter().any(|kw| name_lower.contains(kw))
}

pub fn parse_multi_sz_utf16(bytes: &[u8]) -> Vec<String> {
    let words: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    let mut out = Vec::new();
    let mut start = 0usize;
    for (idx, &w) in words.iter().enumerate() {
        if w == 0 {
            if idx > start {
                let s = String::from_utf16_lossy(&words[start..idx])
                    .trim()
                    .to_string();
                if !s.is_empty() {
                    out.push(s);
                }
            } else {
                start = words.len();
                break;
            }
            start = idx + 1;
        }
    }
    if start < words.len() {
        let s = String::from_utf16_lossy(&words[start..])
            .trim_matches(|c: char| c == '\0' || c.is_whitespace())
            .to_string();
        if !s.is_empty() {
            out.push(s);
        }
    }
    out
}

pub fn decode_utf16_z(bytes: &[u8]) -> String {
    let words: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    let end = words.iter().position(|&w| w == 0).unwrap_or(words.len());
    String::from_utf16_lossy(&words[..end]).trim().to_string()
}

pub fn filetime_bytes_to_date(bytes: &[u8]) -> String {
    if bytes.len() < 8 {
        return String::new();
    }
    let raw = u64::from_le_bytes(bytes[..8].try_into().unwrap_or([0; 8]));
    if raw == 0 {
        return String::new();
    }
    const WINDOWS_TO_UNIX_EPOCH_SECS: i64 = 11_644_473_600;
    let unix_secs = (raw / 10_000_000) as i64 - WINDOWS_TO_UNIX_EPOCH_SECS;
    DateTime::from_timestamp(unix_secs, 0)
        .map(|dt| dt.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

pub fn parse_enum_drivers_text(output: &str) -> HashMap<String, StoreDriverMeta> {
    let mut map = HashMap::new();
    let mut current: Option<StoreDriverMeta> = None;

    let flush = |cur: &mut Option<StoreDriverMeta>, out: &mut HashMap<String, StoreDriverMeta>| {
        if let Some(meta) = cur.take() {
            if !meta.published_name.is_empty() {
                out.insert(meta.published_name.to_ascii_lowercase(), meta);
            }
        }
    };

    for raw in output.lines() {
        let line = raw.trim();
        if line.is_empty() {
            flush(&mut current, &mut map);
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim().to_string();
        if val.is_empty() {
            continue;
        }
        if key == "published name"
            || val.to_ascii_lowercase().starts_with("oem")
                && val.to_ascii_lowercase().ends_with(".inf")
                && current.is_none()
        {
            flush(&mut current, &mut map);
            current = Some(StoreDriverMeta {
                published_name: val,
                ..Default::default()
            });
            continue;
        }
        if let Some(meta) = current.as_mut() {
            match key.as_str() {
                "original name" => meta.original_name = val,
                "provider name" => meta.provider_name = val,
                "class name" => meta.class_name = val,
                "class guid" => meta.class_guid = val,
                "extension id" => meta.extension_id = val,
                "signer name" => meta.signer_name = val,
                "driver version" => {
                    let (d, vstr) = split_driver_date_version(&val);
                    meta.driver_date = d;
                    meta.driver_version = vstr;
                }
                _ => {}
            }
        }
    }
    flush(&mut current, &mut map);
    map
}

pub fn finalize_driver_item(
    dev: &mut DriverDeviceItem,
    driver_store_map: &HashMap<String, StoreDriverMeta>,
) {
    if dev.device_name.is_empty() {
        dev.device_name = dev
            .hardware_ids
            .first()
            .cloned()
            .unwrap_or_else(|| dev.instance_id.clone());
    }

    if !dev.inf_name.is_empty() {
        if let Some(store) = driver_store_map.get(&dev.inf_name.to_ascii_lowercase()) {
            if dev.original_inf_name.is_empty() {
                dev.original_inf_name = store.original_name.clone();
            }
            if dev.provider_name.is_empty() {
                dev.provider_name = store.provider_name.clone();
            }
            if dev.driver_version.is_empty() {
                dev.driver_version = store.driver_version.clone();
            }
            if dev.driver_date.is_empty() {
                dev.driver_date = store.driver_date.clone();
            }
            if dev.signer_name.is_empty() {
                dev.signer_name = store.signer_name.clone();
            }
        }
    }

    dev.is_third_party = is_third_party_inf(&dev.inf_name);
    dev.is_network = is_network_device(
        &dev.class_name,
        &dev.device_name,
        &dev.hardware_ids,
        &dev.compatible_ids,
    );

    let status_lower = dev.status.to_ascii_lowercase();
    let problem_code_active = dev
        .problem_code
        .as_deref()
        .map(|c| !c.trim().is_empty() && c.trim() != "0" && c.trim() != "0x0")
        .unwrap_or(false);
    let missing_by_code = dev
        .problem_code
        .as_deref()
        .map(|c| {
            let clean = c.trim().to_ascii_lowercase();
            clean == "28" || clean == "0x1c"
        })
        .unwrap_or(false);
    let missing_by_inf = dev.inf_name.trim().is_empty()
        && status_lower != "disconnected"
        && !dev.instance_id.starts_with(r"HTREE\");

    dev.has_missing_driver = missing_by_code || missing_by_inf;
    dev.is_problem = problem_code_active || status_lower == "problem" || dev.has_missing_driver;
}

pub fn is_virtual_or_addon_package(
    display_or_inf: &str,
    provider: &str,
    class_name: &str,
    instance_ids: &[String],
) -> bool {
    if instance_ids.iter().any(|id| {
        let up = id.to_ascii_uppercase();
        up.starts_with(r"ROOT\") || up.starts_with(r"SWD\") || up.starts_with(r"UMB\")
    }) {
        return true;
    }
    if class_name.eq_ignore_ascii_case("Extension")
        || class_name.eq_ignore_ascii_case("SoftwareComponent")
        || class_name.eq_ignore_ascii_case("SoftwareDevice")
    {
        return true;
    }
    let hay = format!("{display_or_inf} {provider}").to_ascii_lowercase();
    [
        "virtual",
        "vb-audio",
        "vbcable",
        "vbmmecable",
        "loopback",
        "tevirtualmidi",
        "wintun",
        "tap-windows",
        "vjoy",
        "radmin vpn",
        "ovpn",
    ]
    .iter()
    .any(|kw| hay.contains(kw))
}

fn is_known_unambiguous_non_network_class(class_name: &str) -> bool {
    let cls = class_name.trim();
    [
        "MEDIA",
        "AudioEndpoint",
        "AudioProcessingObject",
        "Display",
        "HIDClass",
        "Printer",
        "Camera",
        "Image",
        "Monitor",
        "Keyboard",
        "Mouse",
        "Firmware",
        "Battery",
        "Biometric",
        "Sensor",
        "SCSIAdapter",
        "HDC",
        "DiskDrive",
        "CDROM",
        "Volume",
    ]
    .iter()
    .any(|k| cls.eq_ignore_ascii_case(k))
}

fn is_ambiguous_or_extension_class(class_name: &str) -> bool {
    let cls = class_name.trim();
    cls.is_empty()
        || cls.eq_ignore_ascii_case("Unknown")
        || cls.eq_ignore_ascii_case("Other devices")
        || cls.eq_ignore_ascii_case("Extension")
        || cls.eq_ignore_ascii_case("SoftwareComponent")
}

pub fn classify_store_package(
    meta: &StoreDriverMeta,
    matched_devices: &[DriverDeviceItem],
) -> DriverPackageEntry {
    let attached = !matched_devices.is_empty();
    let attached_device_names: Vec<String> = matched_devices
        .iter()
        .map(|d| d.device_name.clone())
        .collect();
    let hardware_ids: Vec<String> = {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for d in matched_devices {
            for hw in &d.hardware_ids {
                if seen.insert(hw.clone()) {
                    out.push(hw.clone());
                }
            }
        }
        out
    };
    let instance_ids: Vec<String> = matched_devices
        .iter()
        .map(|d| d.instance_id.clone())
        .collect();

    let class_name = if !meta.class_name.trim().is_empty() {
        meta.class_name.clone()
    } else {
        matched_devices
            .first()
            .map(|d| d.class_name.clone())
            .unwrap_or_default()
    };
    let provider_name = if !meta.provider_name.trim().is_empty() {
        meta.provider_name.clone()
    } else {
        matched_devices
            .first()
            .map(|d| d.provider_name.clone())
            .unwrap_or_default()
    };
    let driver_version = if !meta.driver_version.trim().is_empty() {
        meta.driver_version.clone()
    } else {
        matched_devices
            .first()
            .map(|d| d.driver_version.clone())
            .unwrap_or_default()
    };
    let driver_date = if !meta.driver_date.trim().is_empty() {
        meta.driver_date.clone()
    } else {
        matched_devices
            .first()
            .map(|d| d.driver_date.clone())
            .unwrap_or_default()
    };
    let original_inf = if !meta.original_name.trim().is_empty() {
        meta.original_name.clone()
    } else {
        meta.published_name.clone()
    };

    let display_name = if !attached_device_names.is_empty() {
        if attached_device_names.len() == 1 {
            attached_device_names[0].clone()
        } else {
            format!(
                "{} (+{} thiết bị)",
                attached_device_names[0],
                attached_device_names.len() - 1
            )
        }
    } else if !provider_name.trim().is_empty() {
        format!("{original_inf} ({provider_name})")
    } else {
        original_inf.clone()
    };

    let is_virtual = is_virtual_or_addon_package(
        &format!("{display_name} {original_inf}"),
        &provider_name,
        &class_name,
        &instance_ids,
    );
    let is_problem = matched_devices.iter().any(|d| d.is_problem);

    let store_is_net = meta.class_name.eq_ignore_ascii_case("Net")
        || meta
            .class_guid
            .eq_ignore_ascii_case("{4d36e972-e325-11ce-bfc1-08002be10318}");
    let any_attached_net = matched_devices.iter().any(|d| d.is_network);

    let (group, classification_reason) = if any_attached_net || store_is_net {
        let reason = if attached {
            "Gắn với thiết bị mạng LAN/Wi-Fi/VPN".to_string()
        } else {
            "Nhóm Net trong Driver Store (chưa gắn thiết bị)".to_string()
        };
        (DriverPackageGroup::Network, reason)
    } else if attached {
        let has_definite_non_net = matched_devices
            .iter()
            .any(|d| !is_ambiguous_or_extension_class(&d.class_name));
        if has_definite_non_net {
            let reason = if is_virtual {
                "Driver ảo/bổ sung gắn với thiết bị ngoài mạng (vd. âm thanh ảo, thành phần phần mềm)"
                    .to_string()
            } else {
                "Gắn với thiết bị phần cứng ngoài mạng".to_string()
            };
            (DriverPackageGroup::NonNetworkThirdParty, reason)
        } else {
            (
                DriverPackageGroup::Unclassified,
                "Thiết bị gắn kết không có Class rõ ràng — cần kiểm tra thủ công".to_string(),
            )
        }
    } else if is_known_unambiguous_non_network_class(&class_name) {
        (
            DriverPackageGroup::NonNetworkThirdParty,
            format!("Gói '{class_name}' trong Driver Store (chưa gắn thiết bị)"),
        )
    } else {
        (
            DriverPackageGroup::Unclassified,
            if class_name.is_empty() {
                "Gói trong Driver Store chưa gắn thiết bị và thiếu thông tin nhóm".to_string()
            } else {
                format!(
                    "Gói '{class_name}' chưa gắn thiết bị hoặc là Extension/SoftwareComponent — không tự xếp vào ngoài mạng"
                )
            },
        )
    };

    DriverPackageEntry {
        published_inf: meta.published_name.clone(),
        original_inf,
        display_name,
        class_name,
        class_guid: meta.class_guid.clone(),
        extension_id: meta.extension_id.clone(),
        provider_name,
        driver_version,
        driver_date,
        signer_name: meta.signer_name.clone(),
        group,
        attached_to_device: attached,
        is_virtual_or_addon: is_virtual,
        is_problem,
        attached_device_names,
        hardware_ids,
        instance_ids,
        classification_reason,
    }
}

pub fn build_store_packages_from_map(
    store_map: &HashMap<String, StoreDriverMeta>,
    devices: &[DriverDeviceItem],
) -> Vec<DriverPackageEntry> {
    let mut by_inf: HashMap<String, Vec<DriverDeviceItem>> = HashMap::new();
    for dev in devices {
        if !dev.inf_name.trim().is_empty() {
            by_inf
                .entry(dev.inf_name.trim().to_ascii_lowercase())
                .or_default()
                .push(dev.clone());
        }
    }

    let mut packages: Vec<DriverPackageEntry> = store_map
        .values()
        .filter(|meta| is_third_party_inf(&meta.published_name))
        .map(|meta| {
            let matched = by_inf
                .get(&meta.published_name.trim().to_ascii_lowercase())
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            classify_store_package(meta, matched)
        })
        .collect();

    packages.sort_by(|a, b| {
        a.published_inf
            .to_ascii_lowercase()
            .cmp(&b.published_inf.to_ascii_lowercase())
    });
    packages
}

pub fn parse_driver_backup_scope(mode: &str) -> DriverBackupScope {
    match mode.trim().to_ascii_lowercase().as_str() {
        "network_only" | "network" | "networkonly" => DriverBackupScope::NetworkOnly,
        "third_party_non_network" | "non_network" | "thirdpartynonnetwork" => {
            DriverBackupScope::ThirdPartyNonNetwork
        }
        "all_third_party" | "all" | "allthirdparty" => DriverBackupScope::AllThirdParty,
        _ => DriverBackupScope::SelectedOnly,
    }
}

pub fn scope_to_wire_str(scope: DriverBackupScope) -> &'static str {
    match scope {
        DriverBackupScope::NetworkOnly => "network_only",
        DriverBackupScope::ThirdPartyNonNetwork => "third_party_non_network",
        DriverBackupScope::AllThirdParty => "all_third_party",
        DriverBackupScope::SelectedOnly => "selected",
    }
}

pub fn build_driver_export_plan(
    snapshot: &DriverScanSnapshot,
    scope: DriverBackupScope,
    selected_infs: &[String],
    output_dir: &Path,
) -> DriverExportPlan {
    let mut by_inf: HashMap<String, &DriverPackageEntry> = HashMap::new();
    for pkg in &snapshot.store_packages {
        by_inf.insert(pkg.published_inf.to_ascii_lowercase(), pkg);
    }

    let mut packages = Vec::new();
    let mut seen = HashSet::new();
    let mut pre_skipped = Vec::new();
    let mut unclassified_excluded_count = 0usize;

    match scope {
        DriverBackupScope::AllThirdParty => {
            for pkg in &snapshot.store_packages {
                let key = pkg.published_inf.to_ascii_lowercase();
                if seen.insert(key) {
                    packages.push(pkg.clone());
                }
            }
        }
        DriverBackupScope::NetworkOnly => {
            for pkg in &snapshot.store_packages {
                if pkg.group == DriverPackageGroup::Network {
                    let key = pkg.published_inf.to_ascii_lowercase();
                    if seen.insert(key) {
                        packages.push(pkg.clone());
                    }
                }
            }
        }
        DriverBackupScope::ThirdPartyNonNetwork => {
            for pkg in &snapshot.store_packages {
                match pkg.group {
                    DriverPackageGroup::NonNetworkThirdParty => {
                        let key = pkg.published_inf.to_ascii_lowercase();
                        if seen.insert(key) {
                            packages.push(pkg.clone());
                        }
                    }
                    DriverPackageGroup::Unclassified => {
                        unclassified_excluded_count += 1;
                    }
                    DriverPackageGroup::Network => {}
                }
            }
        }
        DriverBackupScope::SelectedOnly => {
            for raw_inf in selected_infs {
                let trimmed = raw_inf.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let lower = trimmed.to_ascii_lowercase();
                if !is_third_party_inf(trimmed) {
                    pre_skipped.push(DriverExportItem {
                        inf_name: trimmed.to_string(),
                        original_inf_name: String::new(),
                        device_names: Vec::new(),
                        is_network: false,
                        success: false,
                        status: DriverExportStatus::Skipped,
                        group: None,
                        attached_to_device: None,
                        message: "Bỏ qua: chỉ hỗ trợ xuất gói bên thứ ba (oem*.inf), bỏ qua driver inbox Windows.".to_string(),
                    });
                    continue;
                }
                if !seen.insert(lower.clone()) {
                    pre_skipped.push(DriverExportItem {
                        inf_name: trimmed.to_string(),
                        original_inf_name: String::new(),
                        device_names: Vec::new(),
                        is_network: false,
                        success: false,
                        status: DriverExportStatus::Skipped,
                        group: None,
                        attached_to_device: None,
                        message: "Bỏ qua: trùng tên INF đã có trong danh sách xuất.".to_string(),
                    });
                    continue;
                }
                if let Some(pkg) = by_inf.get(&lower) {
                    packages.push((*pkg).clone());
                } else {
                    pre_skipped.push(DriverExportItem {
                        inf_name: trimmed.to_string(),
                        original_inf_name: String::new(),
                        device_names: Vec::new(),
                        is_network: false,
                        success: false,
                        status: DriverExportStatus::Skipped,
                        group: None,
                        attached_to_device: None,
                        message: "Bỏ qua: không tìm thấy gói INF này trong Driver Store hiện tại."
                            .to_string(),
                    });
                }
            }
        }
    }

    DriverExportPlan {
        scope,
        output_dir: output_dir.to_string_lossy().to_string(),
        unique_inf_count: packages.len(),
        packages,
        pre_skipped,
        unclassified_excluded_count,
    }
}
