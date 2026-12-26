use super::{creation_time, filetime};
use std::time::{Duration, UNIX_EPOCH};

/// The creation time: the system's own, else the last-write time (Wine's answer).
#[test]
fn with_no_creation_time_the_last_write_time_stands_for_it() {
    let made = UNIX_EPOCH + Duration::from_secs(100);
    let written = UNIX_EPOCH + Duration::from_secs(200);
    let none = || std::io::Error::from(std::io::ErrorKind::Unsupported);
    assert_eq!(creation_time(Ok(made), Ok(written)).unwrap(), made);
    assert_eq!(creation_time(Err(none()), Ok(written)).unwrap(), written);
    assert!(creation_time(Err(none()), Err(none())).is_err());
}

/// Linux's and macOS's file times as `FILETIME`: ticks of 100 ns since 1601, the rest of a
/// tick dropped (down, also before 1970), nothing before 1601.
#[test]
fn this_systems_times_are_windows_ticks_since_1601() {
    const EPOCH: u64 = 116_444_736_000_000_000;
    assert_eq!(filetime(UNIX_EPOCH), EPOCH);
    assert_eq!(
        filetime(UNIX_EPOCH + Duration::new(1, 150)),
        EPOCH + 10_000_001
    );
    assert_eq!(filetime(UNIX_EPOCH + Duration::new(0, 99)), EPOCH);
    // Part of a tick before 1970 (Linux and macOS keep nanoseconds; Windows' own clock type
    // keeps whole ticks, so there it would be the epoch itself).
    #[cfg(not(windows))]
    assert_eq!(filetime(UNIX_EPOCH - Duration::new(0, 50)), EPOCH - 1);
    assert_eq!(
        filetime(UNIX_EPOCH - Duration::new(1, 0)),
        EPOCH - 10_000_000
    );
    assert_eq!(filetime(UNIX_EPOCH - Duration::new(0, 100)), EPOCH - 1);
    // 2026-01-01 00:00:00 UTC.
    assert_eq!(
        filetime(UNIX_EPOCH + Duration::from_secs(1_767_225_600)),
        134_116_992_000_000_000
    );
    // Before 1601 (not a time Windows' own clock type can hold; Linux's and macOS's can).
    if let Some(t) = UNIX_EPOCH.checked_sub(Duration::from_secs(12_000_000_000)) {
        assert_eq!(filetime(t), 0);
    }
}
