//! A gép adatai a jobb gombos „Gép adatai” ablakhoz: processzor, gyártó és típus, Windows,
//! videókártya, memória és háttértárak (szabad / összes), valamint a kijelzők mérete,
//! felbontása és frissítési frekvenciája. Mind gyors hívás (registry és Win32), nincs WMI,
//! ezért kattintásra, a fő szálon is lekérdezhető, és mindig a pillanatnyi állapotot mutatja.

use crate::reg;
use serde_json::{Value, json};
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::core::PCWSTR;

/// A gép pillanatnyi adatai (nyers számokkal; a megjelenítés a hívó dolga).
pub fn collect() -> Value {
    let cpu = reg::get_string(HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString")
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
        .unwrap_or_default();
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);
    let bios = r"HARDWARE\DESCRIPTION\System\BIOS";
    let maker = reg::get_string(HKEY_LOCAL_MACHINE, bios, "SystemManufacturer").unwrap_or_default();
    let model = reg::get_string(HKEY_LOCAL_MACHINE, bios, "SystemProductName").unwrap_or_default();
    let family = reg::get_string(HKEY_LOCAL_MACHINE, bios, "SystemFamily").unwrap_or_default();
    let (ram_total, ram_free) = memory();
    let (gpus, displays) = displays();
    json!({
        "cpu": cpu, "threads": threads, "maker": maker.trim(), "model": model.trim(), "family": family.trim(),
        "os": os_name(), "gpus": gpus, "ramTotal": ram_total, "ramFree": ram_free,
        "disks": disks(), "displays": displays,
    })
}

/// A Windows neve és változata, pl. „Windows 11 Pro 24H2 (26100)”. A registry ProductName
/// értéke Windows 11-en is „Windows 10”, ezért a buildszám dönt.
fn os_name() -> String {
    let key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let name = reg::get_string(HKEY_LOCAL_MACHINE, key, "ProductName").unwrap_or_else(|| "Windows".into());
    let build = reg::get_string(HKEY_LOCAL_MACHINE, key, "CurrentBuild").unwrap_or_default();
    let name = if build.parse::<u32>().is_ok_and(|b| b >= 22000) { name.replace("Windows 10", "Windows 11") } else { name };
    let ver = reg::get_string(HKEY_LOCAL_MACHINE, key, "DisplayVersion").unwrap_or_default();
    [name, ver, if build.is_empty() { String::new() } else { format!("({build})") }]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A fizikai memória: összes és szabad (bájt).
fn memory() -> (u64, u64) {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    if unsafe { GlobalMemoryStatusEx(&mut m) }.is_ok() { (m.ullTotalPhys, m.ullAvailPhys) } else { (0, 0) }
}

/// A helyi (fix) meghajtók: betűjel, kötetnév, összes és szabad hely (bájt).
fn disks() -> Vec<Value> {
    use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};
    const DRIVE_FIXED: u32 = 3;
    let mask = unsafe { GetLogicalDrives() };
    let mut out = Vec::new();
    for i in 0..26u32 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let letter = char::from(b'A' + i as u8);
        let root: Vec<u16> = format!("{letter}:\\").encode_utf16().chain([0]).collect();
        let root = PCWSTR(root.as_ptr());
        if unsafe { GetDriveTypeW(root) } != DRIVE_FIXED {
            continue;
        }
        let (mut free, mut total) = (0u64, 0u64);
        if unsafe { GetDiskFreeSpaceExW(root, Some(&mut free), Some(&mut total), None) }.is_err() || total == 0 {
            continue;
        }
        let (mut label, mut fs) = ([0u16; 128], [0u16; 64]);
        let _ = unsafe { GetVolumeInformationW(root, Some(&mut label), None, None, None, Some(&mut fs)) };
        let label = String::from_utf16_lossy(&label).trim_end_matches('\0').to_string();
        let fs = String::from_utf16_lossy(&fs).trim_end_matches('\0').to_string();
        // felhős, virtuális meghajtók (pl. Google Drive minden fiókja külön betűjellel): ezek a
        // valódi lemez helyét mutatják, nem saját tárhelyet
        if label.eq_ignore_ascii_case("Google Drive") || !["NTFS", "ReFS", "FAT32", "exFAT", "FAT"].contains(&fs.as_str()) {
            continue;
        }
        out.push(json!({ "letter": letter.to_string(), "label": label, "total": total, "free": free, "fs": fs }));
    }
    out
}

/// A videókártyák neve és az asztalhoz csatolt kijelzők (az elsődleges elöl): név, képátló
/// hüvelykben (az EDID-ből), felbontás és frekvencia.
fn displays() -> (Vec<String>, Vec<Value>) {
    use windows::Win32::Graphics::Gdi::{
        DEVMODEW, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, DISPLAY_DEVICE_PRIMARY_DEVICE, DISPLAY_DEVICEW, ENUM_CURRENT_SETTINGS,
        EnumDisplayDevicesW, EnumDisplaySettingsW,
    };
    const EDD_GET_DEVICE_INTERFACE_NAME: u32 = 1;
    let mut gpus: Vec<String> = Vec::new();
    let mut list = Vec::new();
    let text = |w: &[u16]| String::from_utf16_lossy(w).trim_end_matches('\0').trim().to_string();
    for i in 0.. {
        let mut dd = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        if !unsafe { EnumDisplayDevicesW(PCWSTR::null(), i, &mut dd, 0) }.as_bool() {
            break;
        }
        let adapter = text(&dd.DeviceString);
        let attached = dd.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP != Default::default();
        if !attached {
            continue;
        }
        if !adapter.is_empty() && !gpus.contains(&adapter) {
            gpus.push(adapter);
        }
        let primary = dd.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE != Default::default();
        let mut dm = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
        if !unsafe { EnumDisplaySettingsW(PCWSTR(dd.DeviceName.as_ptr()), ENUM_CURRENT_SETTINGS, &mut dm) }.as_bool() {
            continue;
        }
        // a kijelzőhöz tartozó monitor (az eszközútvonalából a registryben az EDID)
        let mut mon = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        let (mut name, mut inches) = (String::new(), 0.0);
        if unsafe { EnumDisplayDevicesW(PCWSTR(dd.DeviceName.as_ptr()), 0, &mut mon, EDD_GET_DEVICE_INTERFACE_NAME) }.as_bool() {
            if let Some(edid) = edid_of(&text(&mon.DeviceID)) {
                (name, inches) = parse_edid(&edid);
            }
            if name.is_empty() {
                name = text(&mon.DeviceString);
            }
        }
        list.push((
            primary,
            json!({ "name": name, "inches": inches, "w": dm.dmPelsWidth, "h": dm.dmPelsHeight, "hz": dm.dmDisplayFrequency, "primary": primary }),
        ));
    }
    list.sort_by_key(|(p, _)| !*p);
    (gpus, list.into_iter().map(|(_, v)| v).collect())
}

/// A monitor EDID-je a registryből. Az eszközútvonal: `\\?\DISPLAY#GSM5B09#4&…&UID4353#{…}`,
/// a kulcs: `SYSTEM\CurrentControlSet\Enum\DISPLAY\GSM5B09\4&…&UID4353\Device Parameters`.
fn edid_of(interface: &str) -> Option<Vec<u8>> {
    let mut parts = interface.split('#');
    parts.next()?;
    let (model, inst) = (parts.next()?, parts.next()?);
    let key = format!(r"SYSTEM\CurrentControlSet\Enum\DISPLAY\{model}\{inst}\Device Parameters");
    reg::get_binary(HKEY_LOCAL_MACHINE, &key, "EDID").filter(|e| e.len() >= 128)
}

/// Az EDID-ből a monitor neve (0xFC leíró) és a képátló hüvelykben: az első részletes
/// időzítés milliméterei, ha azok hiányoznak, a centiméteres alapméret.
fn parse_edid(e: &[u8]) -> (String, f64) {
    let mut name = String::new();
    for d in (54..126).step_by(18) {
        if e[d] == 0 && e[d + 1] == 0 && e[d + 3] == 0xFC {
            name = e[d + 5..d + 18].iter().take_while(|&&b| b != 0x0A && b != 0).map(|&b| b as char).collect::<String>().trim().to_string();
        }
    }
    let (w_mm, h_mm) = {
        let d = 54;
        let w = (e[d + 12] as u32) | (((e[d + 14] >> 4) as u32) << 8);
        let h = (e[d + 13] as u32) | (((e[d + 14] & 0x0F) as u32) << 8);
        if e[d] != 0 || e[d + 1] != 0 { (w as f64, h as f64) } else { (0.0, 0.0) }
    };
    let (w_mm, h_mm) = if w_mm > 0.0 && h_mm > 0.0 { (w_mm, h_mm) } else { (e[21] as f64 * 10.0, e[22] as f64 * 10.0) };
    let inches = if w_mm > 0.0 && h_mm > 0.0 { ((w_mm * w_mm + h_mm * h_mm).sqrt() / 25.4 * 10.0).round() / 10.0 } else { 0.0 };
    (name, inches)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edid_name_and_size() {
        let mut e = vec![0u8; 128];
        e[21] = 60;
        e[22] = 34;
        // első részletes időzítés: 597 × 336 mm
        e[54] = 1;
        e[54 + 12] = (597 & 0xFF) as u8;
        e[54 + 13] = (336 & 0xFF) as u8;
        e[54 + 14] = (((597 >> 8) as u8) << 4) | ((336 >> 8) as u8);
        // monitornév-leíró
        let d = 72;
        e[d + 3] = 0xFC;
        e[d + 5..d + 12].copy_from_slice(b"LG HDR\n");
        let (name, inches) = parse_edid(&e);
        assert_eq!(name, "LG HDR");
        assert_eq!(inches, 27.0);
    }

    /// A valódi gép adatai (csak kiírja, kézi ellenőrzéshez).
    #[test]
    #[ignore]
    fn live() {
        println!("{:#}", collect());
    }
}
