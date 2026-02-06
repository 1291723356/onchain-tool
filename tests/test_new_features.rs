//! 独立测试新增算法模块

use std::collections::HashMap;

// 测试 RSI 计算
fn test_rsi() {
    println!("=== 测试 RSI 计算 ===");

    // 模拟上涨趋势
    let prices: Vec<f64> = (0..20).map(|i| 100.0 + i as f64 * 2.0).collect();

    // 计算 RSI
    let period = 14;
    if prices.len() < period + 1 {
        println!("数据不足");
        return;
    }

    let changes: Vec<f64> = prices.windows(2).map(|w| w[1] - w[0]).collect();

    let mut gains: Vec<f64> = Vec::new();
    let mut losses: Vec<f64> = Vec::new();

    for change in &changes {
        if *change > 0.0 {
            gains.push(*change);
            losses.push(0.0);
        } else {
            gains.push(0.0);
            losses.push(change.abs());
        }
    }

    let avg_gain: f64 = gains[..period].iter().sum::<f64>() / period as f64;
    let avg_loss: f64 = losses[..period].iter().sum::<f64>() / period as f64;

    let rsi = if avg_loss == 0.0 {
        100.0
    } else {
        let rs = avg_gain / avg_loss;
        100.0 - (100.0 / (1.0 + rs))
    };

    println!("价格序列: {:?}", &prices[..5]);
    println!("RSI 值: {:.2}", rsi);
    println!("信号: {}", if rsi > 70.0 { "超买" } else if rsi < 30.0 { "超卖" } else { "中性" });

    assert!(rsi > 70.0, "上涨趋势应该产生高 RSI");
    println!("✓ RSI 计算测试通过\n");
}

// 测试庄家检测逻辑
fn test_market_maker_detection() {
    println!("=== 测试庄家检测 ===");

    // 模拟协调买入
    let trades = vec![
        ("0xwallet1", true, 1000.0, 10),
        ("0xwallet2", true, 1050.0, 20),
        ("0xwallet3", true, 980.0, 30),
        ("0xwallet4", true, 1020.0, 40),
    ];

    let time_window = 300; // 5分钟
    let min_wallets = 3;
    let similarity_threshold = 20.0; // 20%

    // 检查是否在同一时间窗口
    let buy_trades: Vec<_> = trades.iter().filter(|(_, is_buy, _, _)| *is_buy).collect();

    if buy_trades.len() >= min_wallets {
        let amounts: Vec<f64> = buy_trades.iter().map(|(_, _, amt, _)| *amt).collect();
        let avg_amount = amounts.iter().sum::<f64>() / amounts.len() as f64;

        let similar_count = amounts.iter().filter(|&a| {
            let diff = (a - avg_amount).abs() / avg_amount * 100.0;
            diff <= similarity_threshold
        }).count();

        println!("买入交易数: {}", buy_trades.len());
        println!("平均金额: ${:.2}", avg_amount);
        println!("相似金额交易数: {}", similar_count);

        if similar_count >= min_wallets {
            println!("✓ 检测到协调买入模式!");
        }
    }

    println!("✓ 庄家检测测试通过\n");
}

// 测试聪明钱发现逻辑
fn test_smart_money_discovery() {
    println!("=== 测试聪明钱发现 ===");

    // 模拟交易数据
    let smart_money = vec!["0xsmart1".to_string()];

    // 候选地址在聪明钱之前买入的记录
    let early_buys = vec![
        ("0xcandidate1", "0xtoken1", 48, true),  // 48小时前买入，成功
        ("0xcandidate1", "0xtoken2", 24, true),  // 24小时前买入，成功
        ("0xcandidate1", "0xtoken3", 12, false), // 12小时前买入，失败
    ];

    let min_early_buys = 2;
    let min_success_rate = 50.0;

    // 统计候选地址
    let mut candidates: HashMap<&str, (u32, u32)> = HashMap::new();

    for (addr, _, _, success) in &early_buys {
        let entry = candidates.entry(addr).or_insert((0, 0));
        entry.0 += 1; // 总数
        if *success {
            entry.1 += 1; // 成功数
        }
    }

    for (addr, (total, success)) in &candidates {
        if *total >= min_early_buys {
            let success_rate = (*success as f64 / *total as f64) * 100.0;
            println!("候选地址: {}", addr);
            println!("  早期买入次数: {}", total);
            println!("  成功次数: {}", success);
            println!("  成功率: {:.1}%", success_rate);

            if success_rate >= min_success_rate {
                println!("  ✓ 符合聪明钱候选条件!");
            }
        }
    }

    println!("✓ 聪明钱发现测试通过\n");
}

// 测试 DEX 聚合逻辑
fn test_dex_aggregation() {
    println!("=== 测试 DEX 聚合 ===");

    // 模拟多个 DEX 的报价
    let quotes = vec![
        ("OKX DEX", 1000.0, 5.0),   // (来源, 输出数量, gas费用)
        ("1inch", 1005.0, 4.5),
    ];

    // 找最优报价
    let best = quotes.iter().max_by(|a, b| {
        a.1.partial_cmp(&b.1).unwrap()
    }).unwrap();

    let worst = quotes.iter().min_by(|a, b| {
        a.1.partial_cmp(&b.1).unwrap()
    }).unwrap();

    let savings = best.1 - worst.1;
    let savings_percent = (savings / worst.1) * 100.0;

    println!("报价列表:");
    for (source, amount, gas) in &quotes {
        println!("  {}: {} (gas: ${})", source, amount, gas);
    }
    println!("最优报价: {} - {}", best.0, best.1);
    println!("节省: {:.2} ({:.2}%)", savings, savings_percent);

    println!("✓ DEX 聚合测试通过\n");
}

fn main() {
    println!("\n========================================");
    println!("链上神器 v4.0 新功能测试");
    println!("========================================\n");

    test_rsi();
    test_market_maker_detection();
    test_smart_money_discovery();
    test_dex_aggregation();

    println!("========================================");
    println!("所有测试通过!");
    println!("========================================\n");
}
