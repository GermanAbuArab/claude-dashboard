/// Format a token count as a human-readable string with K/M suffix.
pub fn format_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{}K", n / 1_000)
    } else {
        n.to_string()
    }
}

#[allow(dead_code)]
/// Format bytes as human-readable (B/K/M/G).
pub fn format_bytes(n: u64) -> String {
    if n >= 1_073_741_824 {
        format!("{:.1}G", n as f64 / 1_073_741_824.0)
    } else if n >= 1_048_576 {
        format!("{:.1}M", n as f64 / 1_048_576.0)
    } else if n >= 1_024 {
        format!("{:.1}K", n as f64 / 1_024.0)
    } else {
        format!("{}B", n)
    }
}

#[allow(dead_code)]
/// Format a number with thousands separators.
pub fn format_number(n: u64) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

/// Truncate a string to max_len, appending '…' if needed.
pub fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        let mut t = s
            .chars()
            .take(max_len.saturating_sub(1))
            .collect::<String>();
        t.push('…');
        t
    }
}

/// Format a percentage ratio (0.0–1.0) as "45%".
pub fn format_percent(ratio: f64) -> String {
    format!("{:.0}%", ratio * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_tokens() {
        assert_eq!(format_tokens(500), "500");
        assert_eq!(format_tokens(1_500), "1K");
        assert_eq!(format_tokens(471_000), "471K");
        assert_eq!(format_tokens(1_500_000), "1.5M");
    }

    #[test]
    fn test_format_number() {
        assert_eq!(format_number(1_234_567), "1,234,567");
        assert_eq!(format_number(999), "999");
    }

    #[test]
    fn test_truncate() {
        assert_eq!(truncate("hello world", 5), "hell…");
        assert_eq!(truncate("hi", 10), "hi");
    }
}
