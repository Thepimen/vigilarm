use std::fs;
use std::path::Path;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct SystemTelemetry {
    pub hostname: String,
    pub kernel_release: String,
    pub arch: &'static str,
    pub uptime_secs: u64,
    pub load_avg: [f64; 3],
    pub memory: MemoryMetrics,
    pub process_rss_kb: Option<u64>,
    pub ups_battery: Option<BatteryMetrics>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemoryMetrics {
    pub total_mb: u64,
    pub available_mb: u64,
    pub used_mb: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct BatteryMetrics {
    pub status: String,
    pub on_battery: bool,
    pub capacity_pct: Option<u8>,
    pub voltage_mv: Option<u64>,
    pub current_ma: Option<i64>,
}

pub fn collect_telemetry() -> SystemTelemetry {
    let hostname = read_trimmed("/proc/sys/kernel/hostname").unwrap_or_else(|| "unknown".into());
    let kernel_release =
        read_trimmed("/proc/sys/kernel/osrelease").unwrap_or_else(|| "unknown".into());
    let uptime_secs = read_trimmed("/proc/uptime")
        .and_then(|s| parse_uptime_secs(&s))
        .unwrap_or(0);
    let load_avg = read_trimmed("/proc/loadavg")
        .and_then(|s| parse_load_avg(&s))
        .unwrap_or([0.0, 0.0, 0.0]);
    let memory = fs::read_to_string("/proc/meminfo")
        .ok()
        .map(|s| parse_meminfo(&s))
        .unwrap_or(MemoryMetrics {
            total_mb: 0,
            available_mb: 0,
            used_mb: 0,
        });
    let process_rss_kb = fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| parse_vm_rss_kb(&s));
    let ups_battery = read_battery_metrics();

    SystemTelemetry {
        hostname,
        kernel_release,
        arch: std::env::consts::ARCH,
        uptime_secs,
        load_avg,
        memory,
        process_rss_kb,
        ups_battery,
    }
}

fn read_trimmed(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn parse_uptime_secs(raw: &str) -> Option<u64> {
    raw.split_whitespace()
        .next()?
        .parse::<f64>()
        .ok()
        .map(|v| v as u64)
}

fn parse_load_avg(raw: &str) -> Option<[f64; 3]> {
    let mut parts = raw.split_whitespace();
    let l1 = parts.next()?.parse::<f64>().ok()?;
    let l5 = parts.next()?.parse::<f64>().ok()?;
    let l15 = parts.next()?.parse::<f64>().ok()?;
    Some([l1, l5, l15])
}

pub fn parse_meminfo(raw: &str) -> MemoryMetrics {
    let mut total_kb = 0u64;
    let mut avail_kb = 0u64;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kb = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail_kb = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
        }
    }
    let total_mb = total_kb / 1024;
    let available_mb = avail_kb / 1024;
    let used_mb = total_mb.saturating_sub(available_mb);
    MemoryMetrics {
        total_mb,
        available_mb,
        used_mb,
    }
}

pub fn parse_vm_rss_kb(raw: &str) -> Option<u64> {
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            return rest.split_whitespace().next()?.parse::<u64>().ok();
        }
    }
    None
}

fn read_battery_metrics() -> Option<BatteryMetrics> {
    let base = Path::new("/sys/class/power_supply");
    let entries = fs::read_dir(base).ok()?;
    for entry in entries.flatten() {
        let dir = entry.path();
        if read_trimmed(dir.join("type")).as_deref() != Some("Battery") {
            continue;
        }
        let status = read_trimmed(dir.join("status")).unwrap_or_else(|| "Unknown".into());
        let on_battery = status.eq_ignore_ascii_case("Discharging");
        let capacity_pct = read_trimmed(dir.join("capacity")).and_then(|v| v.parse::<u8>().ok());
        let voltage_mv = read_trimmed(dir.join("voltage_now"))
            .and_then(|v| v.parse::<u64>().ok())
            .map(|uv| uv / 1000);
        let current_ma = read_trimmed(dir.join("current_now"))
            .and_then(|v| v.parse::<i64>().ok())
            .map(|ua| ua / 1000);
        return Some(BatteryMetrics {
            status,
            on_battery,
            capacity_pct,
            voltage_mv,
            current_ma,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_meminfo_correctly() {
        let sample = "MemTotal:        3642368 kB\nMemFree:         3192832 kB\nMemAvailable:    3155968 kB\n";
        let m = parse_meminfo(sample);
        assert_eq!(m.total_mb, 3557);
        assert_eq!(m.available_mb, 3082);
        assert_eq!(m.used_mb, 475);
    }

    #[test]
    fn parses_vm_rss_correctly() {
        let sample = "Name:\tmini-siem\nVmPeak:\t   24512 kB\nVmRSS:\t    8420 kB\n";
        assert_eq!(parse_vm_rss_kb(sample), Some(8420));
    }

    #[test]
    fn parses_uptime_and_loadavg() {
        assert_eq!(parse_uptime_secs("1234.56 9876.54"), Some(1234));
        assert_eq!(parse_load_avg("0.15 0.20 0.25 1/120 456"), Some([0.15, 0.20, 0.25]));
    }
}
