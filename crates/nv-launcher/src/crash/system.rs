//! The player's system for a crash report: the operating system and its version, the processor
//! and its threads, the memory, and the computer's name (only so the report can leave it out).
//! Read from the system itself, only reading: Windows' registry and one memory call; Linux's
//! `/etc/os-release` and `/proc`; macOS's `SystemVersion.plist` and `sysctl`. The readers of the
//! files' text are plain functions, tested on every system.

/// What the report says about the system.
pub struct Facts {
    pub os: String,
    pub cpu: String,
    pub threads: Option<usize>,
    /// Bytes.
    pub memory: Option<u64>,
}

/// This system's facts.
pub fn facts() -> Facts {
    Facts {
        os: os(),
        cpu: cpu().unwrap_or_else(|| format!("not read ({})", std::env::consts::ARCH)),
        threads: std::thread::available_parallelism().ok().map(|n| n.get()),
        memory: memory(),
    }
}

/// Memory in the units Windows' and macOS's own windows show it: `15.6 GB` (of 1024^3 bytes).
pub fn memory_text(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn read(path: &str) -> String {
    std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn sysctl(key: &str) -> Option<String> {
    let out = std::process::Command::new("sysctl")
        .args(["-n", key])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !text.is_empty()).then_some(text)
}

#[cfg(windows)]
fn os() -> String {
    crate::play::win::windows_version()
}

#[cfg(target_os = "linux")]
fn os() -> String {
    linux_os(
        &read("/etc/os-release"),
        &read("/proc/sys/kernel/osrelease"),
    )
}

#[cfg(target_os = "macos")]
fn os() -> String {
    mac_os(&read("/System/Library/CoreServices/SystemVersion.plist"))
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn os() -> String {
    std::env::consts::OS.to_string()
}

#[cfg(windows)]
fn cpu() -> Option<String> {
    crate::play::win::processor_name()
}

#[cfg(target_os = "linux")]
fn cpu() -> Option<String> {
    cpuinfo_model(&read("/proc/cpuinfo"))
}

#[cfg(target_os = "macos")]
fn cpu() -> Option<String> {
    sysctl("machdep.cpu.brand_string")
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn cpu() -> Option<String> {
    None
}

#[cfg(windows)]
fn memory() -> Option<u64> {
    crate::play::win::memory_bytes()
}

#[cfg(target_os = "linux")]
fn memory() -> Option<u64> {
    meminfo_total(&read("/proc/meminfo"))
}

#[cfg(target_os = "macos")]
fn memory() -> Option<u64> {
    sysctl("hw.memsize")?.parse().ok()
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn memory() -> Option<u64> {
    None
}

/// The computer's names, for the report to leave out (macOS: `name.local` and `name`).
pub fn computer_names() -> Vec<String> {
    #[cfg(windows)]
    let names: Vec<String> = std::env::var("COMPUTERNAME")
        .into_iter()
        .chain(crate::play::win::dns_host_name())
        .collect();
    #[cfg(target_os = "linux")]
    let names: Vec<String> = vec![read("/proc/sys/kernel/hostname")];
    #[cfg(target_os = "macos")]
    let names: Vec<String> = sysctl("kern.hostname").into_iter().collect();
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    let names: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for name in names {
        let name = name.trim().to_string();
        if let Some((short, _)) = name.split_once('.') {
            out.push(short.to_string());
        }
        if !name.is_empty() {
            out.push(name);
        }
    }
    out
}

mod parse;
#[cfg(target_os = "macos")]
use parse::mac_os;
#[cfg(target_os = "linux")]
use parse::{cpuinfo_model, linux_os, meminfo_total};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_system_answers() {
        let f = facts();
        assert!(!f.os.is_empty());
        assert!(!f.cpu.is_empty());
        assert!(f.threads.is_some());
    }

    /// Windows: the computer's names hold COMPUTERNAME (NetBIOS: capitals, at most 15 characters)
    /// and the DNS host name, which is the same name without case up to those 15 characters.
    #[cfg(windows)]
    #[test]
    fn windows_gives_both_of_the_computers_names() {
        let netbios = std::env::var("COMPUTERNAME").unwrap();
        let dns = crate::play::win::dns_host_name().expect("a DNS host name");
        assert!(!dns.is_empty() && dns.len() < 256);
        let names = computer_names();
        assert!(names.contains(&netbios), "{names:?}");
        assert!(names.contains(&dns), "{names:?}");
        let short: String = dns.chars().take(15).collect();
        assert!(short.eq_ignore_ascii_case(&netbios), "{dns} and {netbios}");
    }
}
