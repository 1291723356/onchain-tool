//! API 路由模块

pub mod addresses;
pub mod ai;
pub mod chains;
pub mod discovery;
pub mod monitor;
pub mod tokens;
pub mod trending;

use actix_web::web;

/// 配置所有路由
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg
        // 地址相关
        .service(addresses::get_addresses)
        .service(addresses::get_top_addresses)
        .service(addresses::get_address)
        .service(addresses::get_grade_distribution)
        .service(addresses::import_addresses)
        // 代币相关
        .service(tokens::get_tokens)
        .service(tokens::get_token)
        .service(tokens::analyze_token)
        .service(tokens::quick_risk_check)
        .service(tokens::batch_analyze_tokens)
        // AI 信号相关
        .service(ai::get_signals)
        .service(ai::ai_analyze)
        .service(ai::get_unread_count)
        .service(ai::mark_signal_read)
        // 监控相关
        .service(monitor::get_watchlist)
        .service(monitor::add_to_watchlist)
        .service(monitor::remove_from_watchlist)
        .service(monitor::get_monitor_stats)
        // 趋势相关
        .service(trending::get_trending_tokens)
        .service(trending::get_all_trending)
        .service(trending::get_hot_tokens)
        .service(trending::get_smart_money_inflow)
        .service(trending::get_high_buy_pressure)
        .service(trending::get_trending_stats)
        // 新代币发现
        .service(discovery::get_new_pairs)
        .service(discovery::get_filtered_pairs)
        .service(discovery::get_smart_money_picks)
        .service(discovery::get_safe_new_pairs)
        .service(discovery::get_discovery_stats)
        // 多链
        .service(chains::get_chains)
        .service(chains::get_chain_stats);
}
