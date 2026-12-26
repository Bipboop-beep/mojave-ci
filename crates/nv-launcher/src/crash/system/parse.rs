//! Extract system names, processor and memory from operating system text.

/// `/etc/os-release`'s name (`PRETTY_NAME`, else `NAME` and `VERSION_ID`) and the kernel's
/// release: `Ubuntu 24.04.1 LTS (Linux 6.8.0-45-generic)`.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn linux_os(os_release: &str, kernel: &str) -> String {
    let field = |key: &str| {
        os_release.lines().find_map(|l| {
            let v = l.trim().strip_prefix(key)?.strip_prefix('=')?;
            let v = v.trim().trim_matches('"').trim_matches('\'').trim();
            (!v.is_empty()).then(|| v.to_string())
        })
    };
    let name = field("PRETTY_NAME").unwrap_or_else(|| match (field("NAME"), field("VERSION_ID")) {
        (Some(n), Some(v)) => format!("{n} {v}"),
        (Some(n), None) => n,
        _ => "Linux".to_string(),
    });
    match kernel.trim() {
        "" => name,
        k => format!("{name} (Linux {k})"),
    }
}

/// `SystemVersion.plist`'s version and build: `macOS 14.5 (23F79)`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn mac_os(plist: &str) -> String {
    let value = |key: &str| {
        let at = plist.find(&format!("<key>{key}</key>"))?;
        let rest = &plist[at..];
        let start = rest.find("<string>")? + "<string>".len();
        let end = rest[start..].find("</string>")?;
        Some(rest[start..start + end].trim().to_string()).filter(|v| !v.is_empty())
    };
    match (value("ProductVersion"), value("ProductBuildVersion")) {
        (Some(v), Some(b)) => format!("macOS {v} ({b})"),
        (Some(v), None) => format!("macOS {v}"),
        _ => "macOS (version not read)".to_string(),
    }
}

/// `/proc/meminfo`'s `MemTotal`, in bytes.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn meminfo_total(text: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with("MemTotal:"))?;
    let kb: u64 = line["MemTotal:".len()..]
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    Some(kb * 1024)
}

/// `/proc/cpuinfo`'s first `model name` (x86), else its `Model` (Arm boards).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn cpuinfo_model(text: &str) -> Option<String> {
    ["model name", "Model"].iter().find_map(|key| {
        text.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            (k.trim() == *key && !v.trim().is_empty()).then(|| v.trim().to_string())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::super::memory_text;
    use super::{cpuinfo_model, linux_os, mac_os, meminfo_total};

    #[test]
    fn linux_names_itself_from_os_release() {
        let text = "NAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\nPRETTY_NAME=\"Ubuntu 24.04.1 LTS\"\n";
        assert_eq!(
            linux_os(text, "6.8.0-45-generic\n"),
            "Ubuntu 24.04.1 LTS (Linux 6.8.0-45-generic)"
        );
        assert_eq!(
            linux_os("NAME=SteamOS\nVERSION_ID=3.6\n", ""),
            "SteamOS 3.6"
        );
        assert_eq!(linux_os("", "6.1"), "Linux (Linux 6.1)");
    }

    #[test]
    fn macos_names_its_version_and_build() {
        let plist = "<dict>\n\t<key>ProductBuildVersion</key>\n\t<string>23F79</string>\n\t<key>ProductName</key>\n\t<string>macOS</string>\n\t<key>ProductVersion</key>\n\t<string>14.5</string>\n</dict>";
        assert_eq!(mac_os(plist), "macOS 14.5 (23F79)");
        assert_eq!(mac_os(""), "macOS (version not read)");
    }

    #[test]
    fn memory_and_processor_are_read_from_proc() {
        assert_eq!(
            meminfo_total("MemTotal:       16314232 kB\nMemFree: 1 kB\n"),
            Some(16314232 * 1024)
        );
        assert_eq!(meminfo_total("MemFree: 1 kB\n"), None);
        assert_eq!(
            cpuinfo_model("processor\t: 0\nmodel name\t: AMD Custom APU 0405\n").as_deref(),
            Some("AMD Custom APU 0405")
        );
        assert_eq!(
            cpuinfo_model("Model\t\t: Raspberry Pi 5\n").as_deref(),
            Some("Raspberry Pi 5")
        );
        assert_eq!(memory_text(16 * 1024 * 1024 * 1024), "16.0 GB");
    }

    #[test]
    fn incomplete_system_fields_keep_their_precedence() {
        assert_eq!(
            linux_os("PRETTY_NAME=\"\"\nNAME=Example", " \t "),
            "Example"
        );
        assert_eq!(
            mac_os("<key>ProductVersion</key><string>13</string>"),
            "macOS 13"
        );
        assert_eq!(meminfo_total("MemTotal: bad\nMemTotal: 7 kB"), None);
        assert_eq!(
            cpuinfo_model("Model: board\nmodel name: chip").as_deref(),
            Some("chip")
        );
    }
}
