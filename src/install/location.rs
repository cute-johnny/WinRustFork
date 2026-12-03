//! The Wi-Fi network list (#279): since Windows 11 24H2 a desktop app sees the networks around only with location access.
//! That takes Location services (machine), "Let apps access your location" and "Let desktop apps access your location"
//! (the signed-in user), and the Geolocation service (lfsvc), which rust-explorer's install otherwise turns off to save RAM.
//! Each Store app's own location switch is left as it is. Nothing here reads the position.
use crate::*;

const LOC: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location";
const LFSVC: &str = r"HKLM\SYSTEM\CurrentControlSet\Services\lfsvc";

/// The consent keys, in the order they are switched on: machine, user, desktop apps.
fn keys() -> [String; 3] {
    [format!(r"HKLM\{LOC}"), format!(r"HKCU\{LOC}"), format!(r"HKCU\{LOC}\NonPackaged")]
}

/// The data of `name` in `reg query` output ("    Value    REG_SZ    Allow" -> "Allow", "0x4" for a DWORD).
fn reg_value(out: &str, name: &str) -> Option<String> {
    out.lines().map(str::trim).find(|l| l.starts_with(name)).and_then(|l| l.split_whitespace().nth(2)).map(str::to_string)
}

fn query(key: &str, name: &str) -> Option<String> {
    reg_value(&out("reg", &["query", key, "/v", name]).ok()?, name)
}

/// The Geolocation service's start type (4 = disabled).
pub(crate) fn lfsvc_disabled() -> bool {
    query(LFSVC, "Start").as_deref() == Some("0x4")
}

/// Everything the Wi-Fi list needs is on.
pub(crate) fn wifi_location_on() -> bool {
    keys().iter().all(|k| query(k, "Value").as_deref() == Some("Allow")) && !lfsvc_disabled()
}

/// On: the three switches allow, the Geolocation service starts on demand. Off: desktop apps lose location again (the
/// machine-wide switch and the service stay, other programs may use them).
pub(crate) fn set_wifi_location(on: bool) -> Result<(), String> {
    if !on {
        let k = &keys()[2];
        return run("reg", &["add", k, "/v", "Value", "/t", "REG_SZ", "/d", "Deny", "/f"]);
    }
    for k in keys() {
        run("reg", &["add", &k, "/v", "Value", "/t", "REG_SZ", "/d", "Allow", "/f"])?;
    }
    if lfsvc_disabled() {
        run("sc", &["config", "lfsvc", "start=", "demand"])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::reg_value;

    #[test]
    fn reads_reg_query_output() {
        let o = "\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\x\r\n    Value    REG_SZ    Allow\r\n\r\n";
        assert_eq!(reg_value(o, "Value").as_deref(), Some("Allow"));
        assert_eq!(reg_value("    Start    REG_DWORD    0x4\r\n", "Start").as_deref(), Some("0x4"));
        assert_eq!(reg_value("nothing here", "Value"), None);
    }
}
