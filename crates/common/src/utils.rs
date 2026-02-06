//! 工具函数

use chrono::{DateTime, Utc};

/// 格式化大数字 (如 1.5M, 2.3B)
pub fn format_number(n: f64) -> String {
    if n >= 1_000_000_000.0 {
        format!("{:.2}B", n / 1_000_000_000.0)
    } else if n >= 1_000_000.0 {
        format!("{:.2}M", n / 1_000_000.0)
    } else if n >= 1_000.0 {
        format!("{:.2}K", n / 1_000.0)
    } else {
        format!("{:.2}", n)
    }
}

/// 格式化 USD 金额
pub fn format_usd(amount: f64) -> String {
    if amount >= 0.0 {
        format!("${}", format_number(amount))
    } else {
        format!("-${}", format_number(amount.abs()))
    }
}

/// 格式化百分比
pub fn format_percent(value: f64) -> String {
    if value >= 0.0 {
        format!("+{:.2}%", value)
    } else {
        format!("{:.2}%", value)
    }
}

/// 格式化时间差
pub fn format_time_ago(dt: DateTime<Utc>) -> String {
    let now = Utc::now();
    let duration = now.signed_duration_since(dt);

    if duration.num_days() > 0 {
        format!("{}天前", duration.num_days())
    } else if duration.num_hours() > 0 {
        format!("{}小时前", duration.num_hours())
    } else if duration.num_minutes() > 0 {
        format!("{}分钟前", duration.num_minutes())
    } else {
        "刚刚".to_string()
    }
}

/// 截断地址显示 (如 0x1234...5678)
pub fn truncate_address(address: &str, prefix_len: usize, suffix_len: usize) -> String {
    if address.len() <= prefix_len + suffix_len + 3 {
        return address.to_string();
    }
    format!(
        "{}...{}",
        &address[..prefix_len],
        &address[address.len() - suffix_len..]
    )
}

/// 验证以太坊地址格式
pub fn is_valid_eth_address(address: &str) -> bool {
    if !address.starts_with("0x") {
        return false;
    }
    if address.len() != 42 {
        return false;
    }
    address[2..].chars().all(|c| c.is_ascii_hexdigit())
}

/// 验证 Solana 地址格式 (Base58)
pub fn is_valid_solana_address(address: &str) -> bool {
    if address.len() < 32 || address.len() > 44 {
        return false;
    }
    address
        .chars()
        .all(|c| c.is_ascii_alphanumeric() && c != '0' && c != 'O' && c != 'I' && c != 'l')
}

/// 计算胜率
pub fn calculate_win_rate(winning: u64, total: u64) -> f64 {
    if total == 0 {
        return 0.0;
    }
    (winning as f64 / total as f64) * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_number() {
        assert_eq!(format_number(1_500_000_000.0), "1.50B");
        assert_eq!(format_number(2_300_000.0), "2.30M");
        assert_eq!(format_number(45_000.0), "45.00K");
        assert_eq!(format_number(123.45), "123.45");
    }

    #[test]
    fn test_truncate_address() {
        let addr = "0x1234567890abcdef1234567890abcdef12345678";
        assert_eq!(truncate_address(addr, 6, 4), "0x1234...5678");
    }

    #[test]
    fn test_is_valid_eth_address() {
        assert!(is_valid_eth_address(
            "0x1234567890abcdef1234567890abcdef12345678"
        ));
        assert!(!is_valid_eth_address(
            "1234567890abcdef1234567890abcdef12345678"
        ));
        assert!(!is_valid_eth_address("0x123"));
    }
}
