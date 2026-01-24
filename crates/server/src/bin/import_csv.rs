//! CSV 导入脚本 - 将聪明钱地址导入数据库

use common::{AddressGrade, Chain, WalletAddress, WalletStats};
use db::{create_pool, init_schema, Repository};
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use tracing::{error, info, warn};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化日志
    tracing_subscriber::fmt::init();

    // 加载环境变量
    dotenvy::dotenv().ok();

    let csv_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "final_merged_results.csv".to_string());

    info!("Importing addresses from: {}", csv_path);

    // 连接数据库
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:data/addresses.db".to_string());

    // 确保数据目录存在
    std::fs::create_dir_all("data").ok();

    let pool = create_pool(&database_url).await?;
    init_schema(&pool).await?;
    let repo = Repository::new(pool);

    // 读取 CSV
    let file = File::open(&csv_path)?;
    let reader = BufReader::new(file);

    let mut imported = 0;
    let mut skipped = 0;
    let mut high_quality = 0;
    let mut seen_addresses: HashSet<String> = HashSet::new();

    for (line_num, line) in reader.lines().enumerate() {
        // 跳过标题行
        if line_num == 0 {
            continue;
        }

        let line = match line {
            Ok(l) => l,
            Err(e) => {
                warn!("Error reading line {}: {}", line_num, e);
                continue;
            }
        };

        // 解析 CSV 行
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() < 7 {
            continue;
        }

        let address = fields[0].trim().to_lowercase();

        // 跳过无效地址
        if address.is_empty()
            || address == "0x0000000000000000000000000000000000000000"
            || address == "0x000000000000000000000000000000000000dead"
            || !address.starts_with("0x")
            || address.len() != 42
        {
            skipped += 1;
            continue;
        }

        // 跳过重复地址
        if seen_addresses.contains(&address) {
            continue;
        }
        seen_addresses.insert(address.clone());

        // 解析盈亏
        let pnl: f64 = fields[1].trim().parse().unwrap_or(0.0);

        // 解析交易次数
        let trades: u64 = fields[2].trim().parse().unwrap_or(0);

        // 解析标签
        let tags_str = fields[3].trim();
        let tag1 = fields[5].trim();
        let tag2 = fields[6].trim();

        // 跳过 MEV Bot, Official 合约等
        if tag1.contains("MEV")
            || tag1.contains("ParaSwap")
            || tag1.contains("Dead")
            || tag1.contains("销毁")
            || tag2 == "Official" && (tag1.contains("Executor") || tag1.contains("Vault"))
        {
            skipped += 1;
            continue;
        }

        // 解析标签
        let mut tags: Vec<String> = Vec::new();
        if !tag1.is_empty() {
            tags.push(tag1.to_string());
        }
        if !tag2.is_empty() && tag2 != "AI" && tag2 != "Official" {
            tags.push(tag2.to_string());
        }

        // 从 tags_gmgn 提取更多标签
        for tag in tags_str.split(',').map(|s| s.trim()) {
            if !tag.is_empty()
                && !tags.contains(&tag.to_string())
                && !tag.contains("无交易")
                && !tag.contains("保本")
            {
                tags.push(tag.to_string());
            }
        }

        // 计算评分
        let score = calculate_score(pnl, trades, tags_str);
        let grade = AddressGrade::from_score(score);

        // 计算胜率 (基于标签估算)
        let win_rate = estimate_win_rate(tags_str, pnl);

        // 创建钱包地址
        let mut wallet = WalletAddress::new(address.clone(), Chain::Bsc);
        wallet.label = Some(tag1.to_string());
        wallet.tags = tags;
        wallet.score = score;
        wallet.grade = grade;
        wallet.stats = WalletStats {
            total_trades: trades,
            winning_trades: (trades as f64 * win_rate / 100.0) as u64,
            win_rate,
            total_pnl: pnl,
            realized_pnl: pnl,
            unrealized_pnl: 0.0,
            avg_holding_time: 24.0,
            max_profit: pnl.max(0.0),
            max_loss: pnl.min(0.0),
            pnl_7d: 0.0,
            pnl_30d: pnl,
            active_tokens: 0,
        };

        // 保存到数据库
        match repo.save_address(&wallet).await {
            Ok(_) => {
                imported += 1;
                if grade >= AddressGrade::A {
                    high_quality += 1;
                }
                if imported % 100 == 0 {
                    info!("Imported {} addresses...", imported);
                }
            }
            Err(e) => {
                error!("Failed to save address {}: {}", address, e);
            }
        }
    }

    info!("=== Import Complete ===");
    info!("Total imported: {}", imported);
    info!("Skipped: {}", skipped);
    info!("High quality (A+): {}", high_quality);

    // 显示等级分布
    let filter = common::AddressFilter::default();
    let all_addresses = repo.get_addresses(filter).await?;

    let mut grade_counts = [0u32; 5];
    for addr in &all_addresses {
        match addr.grade {
            AddressGrade::S => grade_counts[0] += 1,
            AddressGrade::A => grade_counts[1] += 1,
            AddressGrade::B => grade_counts[2] += 1,
            AddressGrade::C => grade_counts[3] += 1,
            AddressGrade::D => grade_counts[4] += 1,
        }
    }

    info!("=== Grade Distribution ===");
    info!("S: {} addresses", grade_counts[0]);
    info!("A: {} addresses", grade_counts[1]);
    info!("B: {} addresses", grade_counts[2]);
    info!("C: {} addresses", grade_counts[3]);
    info!("D: {} addresses", grade_counts[4]);

    Ok(())
}

/// 计算地址评分
fn calculate_score(pnl: f64, trades: u64, tags: &str) -> f64 {
    let mut score: f64 = 50.0; // 基础分

    // 盈亏评分 (最多 +/- 30 分)
    if pnl > 100_000.0 {
        score += 30.0;
    } else if pnl > 50_000.0 {
        score += 25.0;
    } else if pnl > 20_000.0 {
        score += 20.0;
    } else if pnl > 10_000.0 {
        score += 15.0;
    } else if pnl > 5_000.0 {
        score += 10.0;
    } else if pnl > 1_000.0 {
        score += 5.0;
    } else if pnl > 0.0 {
        score += 2.0;
    } else if pnl > -5_000.0 {
        score -= 5.0;
    } else if pnl > -20_000.0 {
        score -= 15.0;
    } else {
        score -= 25.0;
    }

    // 交易频率评分 (最多 +15 分)
    if trades > 1000 {
        score += 15.0;
    } else if trades > 500 {
        score += 12.0;
    } else if trades > 200 {
        score += 10.0;
    } else if trades > 100 {
        score += 8.0;
    } else if trades > 50 {
        score += 5.0;
    } else if trades > 10 {
        score += 2.0;
    }

    // 标签加分
    if tags.contains("聪明钱") {
        score += 15.0;
    }
    if tags.contains("大户") || tags.contains("豪鲸") {
        score += 10.0;
    }
    if tags.contains("高胜率") || tags.contains("高盈利") || tags.contains("高倍率") {
        score += 8.0;
    }
    if tags.contains("盈利") {
        score += 5.0;
    }

    // 标签减分
    if tags.contains("重度亏损") {
        score -= 20.0;
    }
    if tags.contains("亏损") && !tags.contains("重度") {
        score -= 10.0;
    }

    score.clamp(0.0, 100.0)
}

/// 估算胜率
fn estimate_win_rate(tags: &str, pnl: f64) -> f64 {
    if tags.contains("高胜率") {
        return 70.0;
    }
    if tags.contains("聪明钱") || tags.contains("大户") {
        return 60.0;
    }
    if pnl > 50_000.0 {
        return 65.0;
    }
    if pnl > 10_000.0 {
        return 55.0;
    }
    if pnl > 0.0 {
        return 50.0;
    }
    if pnl > -10_000.0 {
        return 40.0;
    }
    30.0
}
