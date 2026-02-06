//! API 路由模块

pub mod addresses;
pub mod ai;
pub mod backtest;
pub mod chains;
pub mod chips;
pub mod deployer;
pub mod dex;
pub mod discovery;
pub mod hidden_smart_money;
pub mod liquidity;
pub mod market_maker;
pub mod monitor;
pub mod smart_money;
pub mod technical;
pub mod tokens;
pub mod trending;

use actix_web::web;

/// 配置所有路由
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg
        // 地址相关 (注意: 具体路径要在通配路径之前)
        .service(addresses::get_top_addresses)
        .service(addresses::get_grade_distribution)
        .service(addresses::get_address_stats)
        .service(addresses::get_addresses)
        .service(addresses::get_address)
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
        .service(chains::get_chain_stats)
        // 技术分析 (v4.0 新增)
        .service(technical::get_technical_analysis)
        .service(technical::get_technical_signals)
        .service(technical::calculate_technical)
        // DEX 聚合 (v4.0 新增)
        .service(dex::get_quote)
        .service(dex::get_routes)
        .service(dex::get_tokens)
        // 庄家检测 (v4.0 新增)
        .service(market_maker::detect_market_maker)
        .service(market_maker::get_patterns)
        .service(market_maker::get_history)
        // 聪明钱发现 (v4.0 新增)
        .service(smart_money::discover_smart_money)
        .service(smart_money::get_candidates)
        .service(smart_money::verify_candidate)
        .service(smart_money::promote_candidate)
        .service(smart_money::get_discovery_stats)
        // 流动性分析 (v5.0 新增)
        .service(liquidity::get_liquidity_analysis)
        .service(liquidity::get_liquidity_history)
        .service(liquidity::get_liquidity_alerts)
        .service(liquidity::calculate_price_impact)
        // 隐世聪明钱 (v5.0 新增)
        .service(hidden_smart_money::discover_hidden_smart_money)
        .service(hidden_smart_money::get_hidden_smart_money_candidates)
        .service(hidden_smart_money::get_correlations)
        .service(hidden_smart_money::analyze_batch)
        // DEV信誉 (v5.0 新增)
        .service(deployer::get_deployer_reputation)
        .service(deployer::get_deployer_tokens)
        .service(deployer::get_blacklist)
        .service(deployer::get_whitelist)
        // 筹码分析 (v5.0 新增)
        .service(chips::get_chips_distribution)
        .service(chips::get_wallet_clusters)
        .service(chips::get_whale_moves)
        .service(chips::detect_wash_trading)
        .service(chips::get_chips_flow)
        // 回测 (v5.0 新增)
        .service(backtest::run_backtest)
        .service(backtest::get_backtest_results)
        .service(backtest::get_backtest_result)
        .service(backtest::get_strategies);
}
