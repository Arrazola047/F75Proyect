use anyhow::{Context, Result};
use hidapi::{DeviceInfo, HidApi};

/// Known Vendor IDs reported across EPOMAKER x AULA F75 / F75 MAX hardware revisions.
pub const KNOWN_VENDOR_IDS: &[u16] = &[
    0x3554, // OEM / AULA F75 MAX
    0x258A, // BY Tech / Sinowealth
    0x0C45, // Sonix Technology Co., Ltd.
];

/// Vendor-defined Usage Pages used by the AULA F75 MAX firmware (wired and 2.4 GHz dongle).
pub const F75_VENDOR_USAGE_PAGES: &[u16] = &[
    0xFF13, // Main command channel (RGB / status / config)
    0xFF68, // TFT screen channel (128x128 / clock)
    0xFF59, // 2.4 GHz wireless dongle routing
    0xFF60, // 2.4 GHz wireless dongle routing
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidInterfaceInfo {
    pub vendor_id: u16,
    pub product_id: u16,
    pub usage_page: u16,
    pub usage: u16,
    pub interface_number: i32,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub serial_number: Option<String>,
    pub path: String,
}

impl HidInterfaceInfo {
    fn from_device_info(device: &DeviceInfo) -> Self {
        Self {
            vendor_id: device.vendor_id(),
            product_id: device.product_id(),
            usage_page: device.usage_page(),
            usage: device.usage(),
            interface_number: device.interface_number(),
            manufacturer: device.manufacturer_string().map(str::to_owned),
            product: device.product_string().map(str::to_owned),
            serial_number: device.serial_number().map(str::to_owned),
            path: device.path().to_string_lossy().into_owned(),
        }
    }

    pub fn has_f75_vendor_usage_page(&self) -> bool {
        F75_VENDOR_USAGE_PAGES.contains(&self.usage_page)
    }

    pub fn is_f75_candidate(&self) -> bool {
        if KNOWN_VENDOR_IDS.contains(&self.vendor_id) || self.has_f75_vendor_usage_page() {
            return true;
        }

        let matches_name = |value: &Option<String>| {
            value.as_deref().is_some_and(|text| {
                let upper = text.to_ascii_uppercase();
                upper.contains("F75") || upper.contains("AULA") || upper.contains("EPOMAKER")
            })
        };

        matches_name(&self.product) || matches_name(&self.manufacturer)
    }

    pub fn channel_hint(&self) -> &'static str {
        match self.usage_page {
            0x0001 => "Generic Desktop (keyboard/mouse)",
            0x000C => "Consumer Control (media keys)",
            0xFF13 => "Command channel (RGB / status / config)",
            0xFF68 => "TFT screen channel (128x128 / clock)",
            0xFF59 | 0xFF60 => "2.4 GHz wireless dongle routing",
            0xFF00..=0xFFFF => "Vendor-defined",
            _ => "Other",
        }
    }
}

pub fn list_all_devices() -> Result<Vec<HidInterfaceInfo>> {
    let api = HidApi::new().context("failed to initialize HID API")?;
    let mut devices: Vec<HidInterfaceInfo> = api
        .device_list()
        .map(HidInterfaceInfo::from_device_info)
        .collect();

    devices.sort_by_key(|d| {
        (
            d.vendor_id,
            d.product_id,
            d.interface_number,
            d.usage_page,
            d.usage,
        )
    });

    Ok(devices)
}

pub fn find_f75_devices() -> Result<Vec<HidInterfaceInfo>> {
    let all = list_all_devices()?;
    Ok(filter_f75_devices(all))
}

/// Keeps all interfaces belonging to any `(vendor_id, product_id)` that matches
/// known F75 VIDs, product/manufacturer names, or F75 vendor usage pages.
/// This handles 2.4 GHz dongles that spoof Apple's VID/PID (`0x05AC:0x024F`)
/// without falsely matching genuine Apple keyboards.
pub fn filter_f75_devices(devices: Vec<HidInterfaceInfo>) -> Vec<HidInterfaceInfo> {
    let matching_pairs: Vec<(u16, u16)> = devices
        .iter()
        .filter(|d| d.is_f75_candidate())
        .map(|d| (d.vendor_id, d.product_id))
        .collect();

    devices
        .into_iter()
        .filter(|d| matching_pairs.contains(&(d.vendor_id, d.product_id)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_info(vid: u16, usage_page: u16, product: Option<&str>) -> HidInterfaceInfo {
        HidInterfaceInfo {
            vendor_id: vid,
            product_id: 0x024F,
            usage_page,
            usage: 0x0061,
            interface_number: 3,
            manufacturer: None,
            product: product.map(str::to_owned),
            serial_number: None,
            path: "/dev/hidraw7".to_owned(),
        }
    }

    #[test]
    fn matches_known_vendor_ids() {
        for &vid in KNOWN_VENDOR_IDS {
            assert!(sample_info(vid, 0x0001, None).is_f75_candidate());
        }
    }

    #[test]
    fn matches_product_name_case_insensitively() {
        assert!(sample_info(0x9999, 0x0001, Some("aula f75 max 2.4g")).is_f75_candidate());
        assert!(sample_info(0x9999, 0x0001, Some("EPOMAKER Keyboard")).is_f75_candidate());
    }

    #[test]
    fn matches_spoofed_dongle_via_vendor_usage_page() {
        let keyboard_if = sample_info(0x05AC, 0x0001, Some("2.4G Dongle"));
        let dongle_cmd_if = sample_info(0x05AC, 0xFF60, Some("2.4G Dongle"));
        let other = sample_info(0x046D, 0x0001, Some("Logitech Mouse"));

        let matched = filter_f75_devices(vec![keyboard_if, dongle_cmd_if, other]);
        assert_eq!(matched.len(), 2);
        assert!(matched.iter().all(|d| d.vendor_id == 0x05AC));
    }

    #[test]
    fn rejects_unrelated_device() {
        assert!(!sample_info(0x046D, 0x0001, Some("Logitech Mouse")).is_f75_candidate());
        assert!(!sample_info(0x05AC, 0x0001, Some("Apple Keyboard")).is_f75_candidate());
    }
}
