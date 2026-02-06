//! 格式化工具函数

use chrono::{DateTime, Utc};

/// 格式化 USD 金额
pub fn format_usd(value: f64) -> String {
    if value.abs() >= 1_000_000_000.0 {
        format!("${:.2}B", value / 1_000_000_000.0)
    } else if value.abs() >= 1_000_000.0 {
        format!("${:.2}M", value / 1_000_000.0)
    } else if value.abs() >= 1_000.0 {
        format!("${:.2}K", value / 1_000.0)
    } else if value.abs() >= 1.0 {
        format!("${:.2}", value)
    } else if value.abs() >= 0.01 {
        format!("${:.4}", value)
    } else {
        format!("${:.6}", value)
    }
}

/// 格式化数字 (带单位)
pub fn format_number(value: f64) -> String {
    if value.abs() >= 1_000_000_000.0 {
        format!("{:.2}B", value / 1_000_000_000.0)
    } else if value.abs() >= 1_000_000.0 {
        format!("{:.2}M", value / 1_000_000.0)
    } else if value.abs() >= 1_000.0 {
        format!("{:.2}K", value / 1_000.0)
    } else {
        format!("{:.0}", value)
    }
}

/// 格式化百分比
pub fn format_percent(value: f64) -> String {
    format!("{:.2}%", value)
}

/// 格式化地址 (缩短显示)
pub fn format_address(address: &str) -> String {
    if address.len() <= 12 {
        address.to_string()
    } else {
        format!("{}...{}", &address[..6], &address[address.len() - 4..])
    }
}

/// 格式化时间差
pub fn format_time_ago(time: DateTime<Utc>) -> String {
    let now = Utc::now();
    let duration = now.signed_duration_since(time);

    if duration.num_seconds() < 60 {
        "刚刚".to_string()
    } else if duration.num_minutes() < 60 {
        format!("{}分钟前", duration.num_minutes())
    } else if duration.num_hours() < 24 {
        format!("{}小时前", duration.num_hours())
    } else if duration.num_days() < 7 {
        format!("{}天前", duration.num_days())
    } else {
        time.format("%m-%d %H:%M").to_string()
    }
}

/// 格式化日期时间
pub fn format_datetime(time: DateTime<Utc>) -> String {
    time.format("%Y-%m-%d %H:%M:%S").to_string()
}
