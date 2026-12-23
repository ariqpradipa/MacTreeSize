use chrono::{DateTime, Local};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Format byte sizes using macOS Finder's decimal SI units (KB = 1,000 bytes),
/// matching macOS Disk Utility, Storage Settings, and Finder.
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1_000.0;
    const MB: f64 = 1_000_000.0;
    const GB: f64 = 1_000_000_000.0;
    const TB: f64 = 1_000_000_000_000.0;

    let b = bytes as f64;
    if bytes == 0 {
        "0 B".to_string()
    } else if b < KB {
        format!("{bytes} B")
    } else if b < MB {
        format_with_precision(b / KB, "KB")
    } else if b < GB {
        format_with_precision(b / MB, "MB")
    } else if b < TB {
        format_with_precision(b / GB, "GB")
    } else {
        format_with_precision(b / TB, "TB")
    }
}

fn format_with_precision(value: f64, unit: &str) -> String {
    if value >= 100.0 {
        format!("{value:.0} {unit}")
    } else if value >= 10.0 {
        format!("{value:.1} {unit}")
    } else {
        format!("{value:.2} {unit}")
    }
}

/// Format an integer count with thousands separators (e.g. `1,234,567`).
pub fn format_count(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, &ch) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch as char);
    }
    out
}

/// Compact item count (e.g. `48.2k`, `1.4M`) for live telemetry pills.
pub fn format_compact_count(n: u64) -> String {
    if n < 1_000 {
        n.to_string()
    } else if n < 1_000_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        format!("{:.2}M", n as f64 / 1_000_000.0)
    }
}

/// Format scan duration cleanly (`420 ms`, `3.2s`, `1m 14s`).
pub fn format_duration(duration: Duration) -> String {
    let secs = duration.as_secs_f64();
    if secs < 1.0 {
        format!("{} ms", duration.as_millis())
    } else if secs < 60.0 {
        format!("{secs:.1}s")
    } else {
        let total = duration.as_secs();
        format!("{}m {}s", total / 60, total % 60)
    }
}

/// Format Unix timestamp (seconds) into a concise human-friendly date string.
pub fn format_timestamp(unix_secs: Option<i64>) -> String {
    let Some(ts) = unix_secs else {
        return "—".to_string();
    };
    let Some(dt) = DateTime::from_timestamp(ts, 0) else {
        return "—".to_string();
    };
    let local: DateTime<Local> = dt.into();
    let now = Local::now();
    let diff = now.signed_duration_since(local);

    if diff.num_seconds() < 0 {
        return local.format("%b %d, %Y").to_string();
    }
    if diff.num_hours() < 1 {
        let mins = diff.num_minutes().max(1);
        return format!("{mins}m ago");
    }
    if diff.num_hours() < 24 && local.date_naive() == now.date_naive() {
        return format!("Today, {}", local.format("%H:%M"));
    }
    if diff.num_days() < 7 {
        let days = diff.num_days().max(1);
        return format!("{days}d ago");
    }
    if local.format("%Y").to_string() == now.format("%Y").to_string() {
        local.format("%b %d").to_string()
    } else {
        local.format("%b %d, %Y").to_string()
    }
}

/// Format Unix timestamp as full ISO-like timestamp for CSV export.
pub fn format_timestamp_full(unix_secs: Option<i64>) -> String {
    let Some(ts) = unix_secs else {
        return String::new();
    };
    let Some(dt) = DateTime::from_timestamp(ts, 0) else {
        return String::new();
    };
    let local: DateTime<Local> = dt.into();
    local.format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn format_percentage(part: u64, total: u64) -> String {
    if total == 0 || part == 0 {
        return "0.0%".to_string();
    }
    let pct = (part as f64 / total as f64) * 100.0;
    if pct < 0.1 {
        "<0.1%".to_string()
    } else if pct >= 99.95 {
        "100%".to_string()
    } else {
        format!("{pct:.1}%")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes_si_units() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1_500), "1.50 KB");
        assert_eq!(format_bytes(15_400), "15.4 KB");
        assert_eq!(format_bytes(250_000), "250 KB");
        assert_eq!(format_bytes(3_420_000_000), "3.42 GB");
        assert_eq!(format_bytes(1_250_000_000_000), "1.25 TB");
    }

    #[test]
    fn formats_counts_and_durations() {
        assert_eq!(format_count(0), "0");
        assert_eq!(format_count(999), "999");
        assert_eq!(format_count(1_234_567), "1,234,567");
        assert_eq!(format_compact_count(42_500), "42.5k");
        assert_eq!(format_duration(Duration::from_millis(240)), "240 ms");
        assert_eq!(format_duration(Duration::from_millis(2_500)), "2.5s");
        assert_eq!(format_duration(Duration::from_secs(125)), "2m 5s");
        assert_eq!(format_percentage(1, 10_000), "<0.1%");
        assert_eq!(format_percentage(25, 100), "25.0%");
    }
}
