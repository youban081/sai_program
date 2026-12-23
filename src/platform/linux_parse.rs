/// Pure string parsers for Linux `/proc` files.
/// Compiled on Linux and in tests so parsing logic can be verified on Windows too.

/// Memory summary parsed from `/proc/meminfo` (values in KiB).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemInfo {
    pub total_kib: u64,
    pub available_kib: u64,
}

/// CPU tick snapshot parsed from the aggregate `cpu` line of `/proc/stat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuTicks {
    pub total: u64,
    pub idle: u64,
}

/// Parses the effective UID (second column of `Uid:`) from `/proc/self/status`.
pub fn parse_effective_uid(status_content: &str) -> Option<u32> {
    for line in status_content.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            let mut cols = rest.split_whitespace();
            let _real = cols.next()?;
            let effective = cols.next()?;
            return effective.parse::<u32>().ok();
        }
    }
    None
}

/// Parses `MemTotal` and `MemAvailable` (in KiB) from `/proc/meminfo`.
pub fn parse_meminfo(meminfo_content: &str) -> Option<MemInfo> {
    let mut total_kib = None;
    let mut available_kib = None;

    for line in meminfo_content.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kib = rest.split_whitespace().next()?.parse::<u64>().ok();
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            available_kib = rest.split_whitespace().next()?.parse::<u64>().ok();
        }
    }

    Some(MemInfo {
        total_kib: total_kib?,
        available_kib: available_kib?,
    })
}

/// Parses aggregate CPU ticks from the first `cpu ` line of `/proc/stat`.
pub fn parse_cpu_stat(stat_content: &str) -> Option<CpuTicks> {
    let line = stat_content.lines().find(|l| l.starts_with("cpu "))?;
    let values: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse::<u64>().ok())
        .collect();

    if values.len() < 4 {
        return None;
    }

    let idle = values[3].saturating_add(values.get(4).copied().unwrap_or(0));
    let total = values.iter().copied().sum();
    Some(CpuTicks { total, idle })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_effective_uid_from_proc_status() {
        let sample = "Name:\tsai_program\nState:\tR (running)\nUid:\t1000\t0\t0\t0\n";
        assert_eq!(parse_effective_uid(sample), Some(0));

        let non_root = "Uid:\t1000\t1000\t1000\t1000\n";
        assert_eq!(parse_effective_uid(non_root), Some(1000));

        assert_eq!(parse_effective_uid("Name:\tfoo\n"), None);
    }

    #[test]
    fn parses_meminfo_values() {
        let sample = "\
MemTotal:       16384000 kB
MemFree:         4096000 kB
MemAvailable:   10240000 kB
";
        assert_eq!(
            parse_meminfo(sample),
            Some(MemInfo {
                total_kib: 16_384_000,
                available_kib: 10_240_000,
            })
        );
        assert_eq!(parse_meminfo("MemTotal: 1024 kB\n"), None);
    }

    #[test]
    fn parses_aggregate_cpu_stat() {
        let sample = "\
cpu  100 20 30 400 50 10 5 0 0 0
cpu0 50 10 15 200 25 5 2 0 0 0
";
        assert_eq!(
            parse_cpu_stat(sample),
            Some(CpuTicks {
                total: 615,
                idle: 450,
            })
        );
        assert_eq!(parse_cpu_stat("cpu  10 20\n"), None);
    }
}
