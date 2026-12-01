use super::classify::{build_store_packages_from_map, parse_enum_drivers_text, StoreDriverMeta};
#[cfg(windows)]
use super::classify::{
    decode_utf16_z, filetime_bytes_to_date, finalize_driver_item, parse_multi_sz_utf16,
};
use crate::logger::AppLogger;
use crate::models::{DriverDeviceItem, DriverPackageGroup, DriverScanSnapshot};
use crate::system::command_hidden;
use std::collections::HashMap;

#[cfg(windows)]
fn enumerate_devices_setupapi(
    driver_store_map: &HashMap<String, StoreDriverMeta>,
) -> Result<Vec<DriverDeviceItem>, String> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        CM_Get_DevNode_Status, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo,
        SetupDiGetClassDevsW, SetupDiGetDeviceInstanceIdW, SetupDiGetDevicePropertyW,
        SetupDiGetDeviceRegistryPropertyW, DIGCF_ALLCLASSES, DN_HAS_PROBLEM, DN_STARTED, HDEVINFO,
        SPDRP_CLASS, SPDRP_CLASSGUID, SPDRP_COMPATIBLEIDS, SPDRP_DEVICEDESC, SPDRP_FRIENDLYNAME,
        SPDRP_HARDWAREID, SPDRP_MFG, SP_DEVINFO_DATA,
    };
    use windows_sys::Win32::Devices::Properties::{
        DEVPKEY_Device_DriverDate, DEVPKEY_Device_DriverInfPath, DEVPKEY_Device_DriverProvider,
        DEVPKEY_Device_DriverVersion, DEVPROPKEY,
    };
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;

    struct DeviceInfoSet(HDEVINFO);
    impl Drop for DeviceInfoSet {
        fn drop(&mut self) {
            unsafe {
                SetupDiDestroyDeviceInfoList(self.0);
            }
        }
    }

    unsafe fn read_reg_str(hdev: HDEVINFO, dev_data: &SP_DEVINFO_DATA, prop: u32) -> String {
        let mut reg_ty: u32 = 0;
        let mut req: u32 = 0;
        SetupDiGetDeviceRegistryPropertyW(
            hdev,
            dev_data,
            prop,
            &mut reg_ty,
            std::ptr::null_mut(),
            0,
            &mut req,
        );
        if req == 0 {
            return String::new();
        }
        let mut buf = vec![0u8; req as usize];
        if SetupDiGetDeviceRegistryPropertyW(
            hdev,
            dev_data,
            prop,
            &mut reg_ty,
            buf.as_mut_ptr(),
            req,
            &mut req,
        ) == 0
        {
            return String::new();
        }
        decode_utf16_z(&buf)
    }

    unsafe fn read_reg_multi_sz(
        hdev: HDEVINFO,
        dev_data: &SP_DEVINFO_DATA,
        prop: u32,
    ) -> Vec<String> {
        let mut reg_ty: u32 = 0;
        let mut req: u32 = 0;
        SetupDiGetDeviceRegistryPropertyW(
            hdev,
            dev_data,
            prop,
            &mut reg_ty,
            std::ptr::null_mut(),
            0,
            &mut req,
        );
        if req == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u8; req as usize];
        if SetupDiGetDeviceRegistryPropertyW(
            hdev,
            dev_data,
            prop,
            &mut reg_ty,
            buf.as_mut_ptr(),
            req,
            &mut req,
        ) == 0
        {
            return Vec::new();
        }
        parse_multi_sz_utf16(&buf)
    }

    unsafe fn read_devprop_bytes(
        hdev: HDEVINFO,
        dev_data: &SP_DEVINFO_DATA,
        key: &DEVPROPKEY,
    ) -> Vec<u8> {
        let mut prop_ty: u32 = 0;
        let mut req: u32 = 0;
        SetupDiGetDevicePropertyW(
            hdev,
            dev_data,
            key,
            &mut prop_ty,
            std::ptr::null_mut(),
            0,
            &mut req,
            0,
        );
        if req == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u8; req as usize];
        if SetupDiGetDevicePropertyW(
            hdev,
            dev_data,
            key,
            &mut prop_ty,
            buf.as_mut_ptr(),
            req,
            &mut req,
            0,
        ) == 0
        {
            return Vec::new();
        }
        buf
    }

    let raw_hdev = unsafe {
        SetupDiGetClassDevsW(
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            DIGCF_ALLCLASSES,
        )
    };
    if raw_hdev == INVALID_HANDLE_VALUE as isize {
        return Err("SetupDiGetClassDevsW không thể liệt kê thiết bị.".to_string());
    }
    let hdev = DeviceInfoSet(raw_hdev);

    let mut devices = Vec::new();
    let mut index: u32 = 0;

    loop {
        let mut dev_data: SP_DEVINFO_DATA = unsafe { std::mem::zeroed() };
        dev_data.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
        if unsafe { SetupDiEnumDeviceInfo(hdev.0, index, &mut dev_data) } == 0 {
            break;
        }
        index += 1;

        let mut inst_buf = [0u16; 512];
        let mut inst_req = 0u32;
        let instance_id = if unsafe {
            SetupDiGetDeviceInstanceIdW(
                hdev.0,
                &dev_data,
                inst_buf.as_mut_ptr(),
                inst_buf.len() as u32,
                &mut inst_req,
            )
        } != 0
        {
            let end = inst_buf.iter().position(|&c| c == 0).unwrap_or(0);
            String::from_utf16_lossy(&inst_buf[..end])
        } else {
            String::new()
        };

        if instance_id.is_empty() || instance_id.eq_ignore_ascii_case(r"HTREE\ROOT\0") {
            continue;
        }

        let friendly = unsafe { read_reg_str(hdev.0, &dev_data, SPDRP_FRIENDLYNAME) };
        let desc = unsafe { read_reg_str(hdev.0, &dev_data, SPDRP_DEVICEDESC) };
        let device_name = if !friendly.is_empty() { friendly } else { desc };
        let class_name = unsafe { read_reg_str(hdev.0, &dev_data, SPDRP_CLASS) };
        let class_guid = unsafe { read_reg_str(hdev.0, &dev_data, SPDRP_CLASSGUID) };
        let manufacturer = unsafe { read_reg_str(hdev.0, &dev_data, SPDRP_MFG) };
        let hardware_ids = unsafe { read_reg_multi_sz(hdev.0, &dev_data, SPDRP_HARDWAREID) };
        let compatible_ids = unsafe { read_reg_multi_sz(hdev.0, &dev_data, SPDRP_COMPATIBLEIDS) };

        let inf_name = decode_utf16_z(unsafe {
            &read_devprop_bytes(hdev.0, &dev_data, &DEVPKEY_Device_DriverInfPath)
        });
        let driver_version = decode_utf16_z(unsafe {
            &read_devprop_bytes(hdev.0, &dev_data, &DEVPKEY_Device_DriverVersion)
        });
        let provider_name = decode_utf16_z(unsafe {
            &read_devprop_bytes(hdev.0, &dev_data, &DEVPKEY_Device_DriverProvider)
        });
        let driver_date = filetime_bytes_to_date(unsafe {
            &read_devprop_bytes(hdev.0, &dev_data, &DEVPKEY_Device_DriverDate)
        });

        let mut dn_status: u32 = 0;
        let mut prob_code: u32 = 0;
        let cr =
            unsafe { CM_Get_DevNode_Status(&mut dn_status, &mut prob_code, dev_data.DevInst, 0) };

        let (status, problem_code, problem_status) = if cr == 0 {
            if (dn_status & DN_HAS_PROBLEM) != 0 {
                (
                    "Problem".to_string(),
                    Some(prob_code.to_string()),
                    Some(format!("CM_PROB_{prob_code}")),
                )
            } else if (dn_status & DN_STARTED) != 0 {
                ("Started".to_string(), None, None)
            } else {
                ("Stopped".to_string(), None, None)
            }
        } else {
            ("Disconnected".to_string(), None, None)
        };

        let mut item = DriverDeviceItem {
            instance_id,
            device_name,
            class_name,
            class_guid,
            manufacturer,
            status,
            problem_code,
            problem_status,
            inf_name,
            original_inf_name: String::new(),
            provider_name,
            driver_version,
            driver_date,
            signer_name: String::new(),
            hardware_ids,
            compatible_ids,
            is_third_party: false,
            is_network: false,
            is_problem: false,
            has_missing_driver: false,
        };
        finalize_driver_item(&mut item, driver_store_map);
        devices.push(item);
    }

    Ok(devices)
}

pub fn list_driver_snapshot(logger: &AppLogger) -> Result<DriverScanSnapshot, String> {
    let store_map = match command_hidden("pnputil").args(["/enum-drivers"]).output() {
        Ok(out) if out.status.success() => {
            parse_enum_drivers_text(&String::from_utf8_lossy(&out.stdout))
        }
        _ => HashMap::new(),
    };

    #[cfg(windows)]
    let devices = enumerate_devices_setupapi(&store_map)?;
    #[cfg(not(windows))]
    let devices: Vec<DriverDeviceItem> = Vec::new();

    let store_packages = build_store_packages_from_map(&store_map, &devices);
    let net_pkg = store_packages
        .iter()
        .filter(|p| p.group == DriverPackageGroup::Network)
        .count();
    let non_net_pkg = store_packages
        .iter()
        .filter(|p| p.group == DriverPackageGroup::NonNetworkThirdParty)
        .count();
    let unclass_pkg = store_packages
        .iter()
        .filter(|p| p.group == DriverPackageGroup::Unclassified)
        .count();
    let detached_pkg = store_packages
        .iter()
        .filter(|p| !p.attached_to_device)
        .count();

    logger.info(format!(
        "Đã quét {} thiết bị (lỗi/thiếu: {}) và {} gói Driver Store oem*.inf (mạng: {}, ngoài mạng: {}, chưa xác định: {}, chưa gắn thiết bị: {})",
        devices.len(),
        devices.iter().filter(|d| d.is_problem).count(),
        store_packages.len(),
        net_pkg,
        non_net_pkg,
        unclass_pkg,
        detached_pkg,
    ));

    Ok(DriverScanSnapshot {
        devices,
        store_packages,
    })
}

pub fn list_devices(logger: &AppLogger) -> Result<Vec<DriverDeviceItem>, String> {
    Ok(list_driver_snapshot(logger)?.devices)
}
