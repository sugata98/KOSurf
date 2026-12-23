//! Cache limits for the saved WPE browser profile.

const MIB: u64 = 1024 * 1024;
const ENTER_LOW_MEMORY_KIB: u64 = 96 * 1024;
const LEAVE_LOW_MEMORY_KIB: u64 = 160 * 1024;
const LOW_DISK_BYTES: u64 = 48 * MIB;
const TRIM_INTERVAL_SECONDS: u64 = 60 * 60;

// A page process may use this much before WebKit starts dropping its caches.
const PAGE_LIMIT_MIB: u32 = 384;
const PAGE_LIMIT_ROOMY_MIB: u32 = 512;
const ROOMY_KIB: u64 = 600 * 1024;

const LOW_MEMORY: u32 = 1;
const TRIM_DISK: u32 = 2;

fn available_memory_kib(meminfo: &str) -> Option<u64> {
    let line = meminfo
        .lines()
        .find_map(|line| line.strip_prefix("MemAvailable:"))?;
    let mut fields = line.split_whitespace();
    let value = fields.next()?.parse().ok()?;
    (fields.next() == Some("kB")).then_some(value)
}

fn policy(
    available_kib: Option<u64>,
    constrained: bool,
    available_disk_bytes: u64,
    seconds_since_trim: u64,
) -> u32 {
    let constrained = match available_kib {
        Some(kib) if kib <= ENTER_LOW_MEMORY_KIB => true,
        Some(kib) if kib >= LEAVE_LOW_MEMORY_KIB => false,
        _ => constrained,
    };
    let trim = available_disk_bytes < LOW_DISK_BYTES && seconds_since_trim >= TRIM_INTERVAL_SECONDS;
    u32::from(constrained) * LOW_MEMORY | u32::from(trim) * TRIM_DISK
}

#[no_mangle]
pub extern "C" fn kosurf_cache_policy(
    constrained: u32,
    available_disk_bytes: u64,
    seconds_since_trim: u64,
) -> u32 {
    let available_kib = std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|meminfo| available_memory_kib(&meminfo));
    policy(
        available_kib,
        constrained != 0,
        available_disk_bytes,
        seconds_since_trim,
    )
}

fn page_limit_mib(available_kib: Option<u64>) -> u32 {
    match available_kib {
        Some(kib) if kib >= ROOMY_KIB => PAGE_LIMIT_ROOMY_MIB,
        _ => PAGE_LIMIT_MIB,
    }
}

#[no_mangle]
pub extern "C" fn kosurf_page_limit_mib() -> u32 {
    page_limit_mib(
        std::fs::read_to_string("/proc/meminfo")
            .ok()
            .and_then(|meminfo| available_memory_kib(&meminfo)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_available_memory_in_kib() {
        assert_eq!(
            available_memory_kib("MemFree: 4321 kB\nMemAvailable: 126553 kB\n"),
            Some(126553)
        );
        assert_eq!(available_memory_kib("MemFree: 4321 kB\n"), None);
        assert_eq!(available_memory_kib("MemAvailable: 126553 MB\n"), None);
    }

    #[test]
    fn uses_hysteresis_and_retains_mode_when_metrics_are_missing() {
        assert_eq!(
            policy(Some(ENTER_LOW_MEMORY_KIB), false, u64::MAX, 0),
            LOW_MEMORY
        );
        assert_eq!(policy(Some(128 * 1024), true, u64::MAX, 0), LOW_MEMORY);
        assert_eq!(policy(Some(128 * 1024), false, u64::MAX, 0), 0);
        assert_eq!(policy(Some(LEAVE_LOW_MEMORY_KIB), true, u64::MAX, 0), 0);
        assert_eq!(policy(None, true, u64::MAX, 0), LOW_MEMORY);
    }

    #[test]
    fn page_limit_grows_only_with_room_to_spare() {
        assert_eq!(page_limit_mib(Some(ROOMY_KIB)), 512);
        assert_eq!(page_limit_mib(Some(ROOMY_KIB - 1)), 384);
        assert_eq!(page_limit_mib(None), 384);
    }

    #[test]
    fn trims_on_low_space_only_after_the_cooldown() {
        assert_eq!(policy(None, false, LOW_DISK_BYTES - 1, 0), 0);
        assert_eq!(
            policy(None, false, LOW_DISK_BYTES, TRIM_INTERVAL_SECONDS),
            0
        );
        assert_eq!(
            policy(None, false, LOW_DISK_BYTES - 1, TRIM_INTERVAL_SECONDS),
            TRIM_DISK
        );
        assert_eq!(policy(None, false, u64::MAX, TRIM_INTERVAL_SECONDS), 0);
    }
}
