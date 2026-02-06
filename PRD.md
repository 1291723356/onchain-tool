# 链上神器 - 产品需求文档 (PRD) v5.0

> **更新日期**: 2026-02-06
> **版本**: v5.0 (流动性分析 + 隐世聪明钱 + DEV信誉 + 筹码分析)

## 一、产品概述

### 1.1 产品名称
**ohchain-tool** - 多链 Memecoin AI 智能分析平台

### 1.2 产品定位
一站式 Memecoin 链上分析工具，集成 AI 智能分析、聪明钱追踪、代币风险评估、实时信号监控、趋势分析等功能。**支持多链**（Solana、BSC、ETH、Base、Tron）。

### 1.3 核心价值
- **AI 智能分析**：基于 Grok AI 生成专业的代币分析报告
- **链上数据分析**：老鼠仓检测、同源钱包分析、Dev 行为追踪
- **聪明钱筛选**：多维度权重算法筛选优质地址
- **实时信号监控**：监控聪明钱交易，第一时间获取买入信号
- **风险评估系统**：综合评分体系，量化代币风险
- **多时间框架趋势分析**：跨时间周期聚合分析，识别持续热门代币
- **多链支持**：支持 Solana、ETH、BSC、Base、Tron 等主流链
- **狙击信号检测**：识别被狙击的新代币
- **RSI 技术指标**：相对强弱指数分析，识别超买超卖信号
- **庄家检测算法**：识别协调买入、对倒洗盘、拉盘砸盘等庄家行为
- **聪明钱发现**：自动发现隐藏的聪明钱地址
- **DEX 聚合交易**：集成 OKX DEX 和 1inch，获取最优报价
- **流动性池分析**：池子深度、滑点计算、健康度评分 (v5.0 新增)
- **隐世聪明钱发现**：关联分析找出真正的早期买家 (v5.0 新增)
- **DEV 信誉系统**：部署者历史追踪、跑路模式识别 (v5.0 新增)
- **筹码分布分析**：庄家筹码追踪、持仓集中度分析 (v5.0 新增)
- **实时 WebSocket 监控**：池子变化、新币发射实时预警 (v5.0 新增)
- **准确度优势**：通过筹码分析和注意力经济量化建立安全边际
- **结论导向**：不仅提供数据，更提供可执行的投资结论和买入点位建议

### 1.4 本次审查与修复 (2026-02-06)

本次针对服务端“接口返回模拟数据”与“筛选参数不生效”进行了专项修复，目标是保证接口语义真实、可审计。

**已完成修复**：
- `GET /api/technical/{chain}/{address}`：改为基于 `price_history + TechnicalSignalEngine` 实时分析，不再返回硬编码 RSI。
- `POST /api/dex/quote`、`GET /api/dex/tokens/{chain}`：改为接入 `DexAggregator`，失败时返回明确网关错误，不再伪造报价。
- `GET /api/market-maker/detect/{chain}/{address}`、`GET /api/market-maker/history/{chain}/{address}`：改为基于交易/价格数据真实检测并落库查询。
- `GET /api/smart-money/discover`、`GET /api/smart-money/candidates`、`POST /api/smart-money/verify/{address}`、`POST /api/smart-money/promote/{address}`、`GET /api/smart-money/stats`：改为真实发现、状态更新与统计计算。
- `GET /api/liquidity/{chain}/{token}`、`GET /api/liquidity/{chain}/{token}/history`、`GET /api/liquidity/alerts`、`POST /api/liquidity/calculate-impact`：改为真实池子数据分析与历史事件计算。
- `GET /api/hidden-smart-money/discover/{address}`、`POST /api/hidden-smart-money/analyze-batch`：改为接入 `CorrelationAnalyzer`，并保存候选结果。
- `POST /api/backtest/run`：改为接入 `BacktestEngine` 真实回测并写入 `backtest_results/backtest_trades`；移除未实现策略占位 `market_maker_track`。
- `Repository::get_signals`：修复 `signal_types`、`min_strength` 过滤无效的问题。

**仍保留待实现（改为显式未实现响应）**：
- `GET /api/chips/{chain}/{token}/whale-moves`
- `POST /api/chips/detect-wash-trading`
- `GET /api/chips/{chain}/{token}/flow`

---

## 二、核心功能模块

### 2.1 模块一：AI 信号引擎 (新增)

**功能描述**：类似 debot.ai 的 AI 智能信号系统

**数据来源**：
- GMGN API：钱包数据、交易数据、代币信息
- 链上数据分析：持仓分布、资金流向
- AI 分析：Grok API 生成智能报告

**AI 报告维度**：
| 维度 | 说明 |
|------|------|
| 老鼠仓比例 | 可能拥有内幕信息的钱包持仓比例 |
| 同源钱包数 | Top 持仓中资金来源相同的钱包数量 |
| 转入钱包数 | Top 持仓中存在代币转入行为的钱包数 |
| Dev 持仓 | 开发者持仓比例 |
| Dev 历史 | 开发者历史发币数量和归零数量 |
| KOL 参与 | KOL 数量和买入金额 |
| Top10 集中度 | 前10持仓者的总持仓比例 |

**风险评分算法**：
```
总风险分 = Dev持仓风险(25) + Dev历史风险(20) + 老鼠仓风险(20)
         + 同源钱包风险(15) + 持仓集中度风险(15) + KOL参与度(5)
```

**风险等级**：
- 0-15分：安全 (绿色)
- 15-30分：低风险 (黄绿色)
- 30-50分：中等风险 (橙色)
- 50-70分：高风险 (橙红色)
- 70-100分：极高风险 (红色)

**AI 叙事总结**：
- 自动分析代币叙事主题
- 市场情绪判断（看涨/看跌/中性）
- 潜在催化剂识别

### 2.2 模块二：聪明钱地址筛选器

**权重计算算法**：
| 指标 | 权重 | 说明 |
|------|------|------|
| 盈利水平 | 30% | 30天实现盈利金额 |
| 胜率 | 25% | 加权胜率（5x+收益权重更高）|
| 交易频率 | 15% | 适中为佳，排除 PVP 选手 |
| 风险控制 | 15% | 蜜罐比例、亏损控制 |
| 稳定性 | 15% | 持仓时间、ROI 效率 |

**评分等级**：
- S级 (85+)：顶级聪明钱，强烈推荐跟踪
- A级 (70-84)：优质地址，推荐跟踪
- B级 (55-69)：良好地址，可选跟踪
- C级 (40-54)：普通地址，谨慎跟踪
- D级 (<40)：不推荐跟踪

### 2.3 模块三：代币分析引擎

**核心指标**：
1. **Dev 分析**
   - 持仓比例（>20% 高风险）
   - 历史发币数量（>10个 = 连续发盘者）
   - 归零币数量

2. **持仓分布**
   - Top10 持仓比例
   - 巨鲸数量（持仓>2%）
   - 老鼠仓检测
   - 同源钱包检测

3. **KOL 参与度**
   - KOL 数量（0 = 断头盘风险）
   - KOL 买入金额
   - KOL 买入时间点

4. **流动性分析**
   - 流动性金额
   - 流动性锁定状态

### 2.4 模块四：实时监控引擎

**监控策略**：
- 只跟踪 A/S 级聪明钱
- 过滤高风险代币
- 实时推送交易信号

**信号类型**：
- 聪明钱买入信号
- 大额交易告警
- 新代币早期买入
- 异常资金流动

**通知渠道**：
- 网页实时推送 (WebSocket)
- Telegram Bot（可选）

### 2.5 模块五：综合仪表盘

**数据展示**：
- 地址评分排行榜
- 等级分布统计图
- AI 信号列表
- 实时信号流
- 代币分析报告

### 2.6 模块六：多时间框架趋势分析器 (新增)

**功能描述**：基于 gmgn-TrendingAnalyzer 的多时间框架聚合分析

**时间框架**：
- 1m (1分钟)
- 5m (5分钟)
- 1h (1小时)
- 6h (6小时)
- 24h (24小时)

**聚合指标**：
| 指标 | 计算方式 | 说明 |
|------|----------|------|
| avg_price | 平均值 | 各时间框架的平均价格 |
| avg_volume | 平均值 | 各时间框架的平均交易量 |
| median_market_cap | 中位数 | 市值的稳健统计 |
| consistency_count | 计数 | 出现在多少个时间框架中 |
| avg_price_change | 平均值 | 平均价格变化百分比 |

**筛选条件**：
- 最小交易量阈值：1000
- 最小市值阈值：10000
- 最小一致性计数：3（至少出现在3个时间框架）

**可视化**：
- 散点图：市值 vs 交易量（对数刻度）
- 气泡大小：一致性计数
- 颜色梯度：平均价格变化

### 2.7 模块七：新代币发现引擎 (新增)

**功能描述**：实时发现和分析新上线代币

**数据来源**：
- 新交易对监控 (new_pairs)
- Pump.Fun 代币进度监控
- 狙击信号检测

**新交易对监控**：
```
GET /defi/quotation/v1/pairs/{chain}/new_pairs
参数：
- limit: 最多50个
- orderby: open_timestamp
- direction: desc
- filters[]: not_honeypot
```

**Pump.Fun 代币进度**：
```
GET /defi/quotation/v1/rank/sol/pump
参数：
- limit: 最多50个
- orderby: progress (bonding curve 进度)
- direction: desc
- pump: true
```

**狙击信号检测**：
```
GET /defi/quotation/v1/signals/sol/snipe_new
参数：
- size: 最多39个
- is_show_alert: false
- featured: false
```

### 2.8 模块八：多链支持 (新增)

**支持的链**：
| 链 | 代码 | 状态 |
|----|------|------|
| Solana | sol | ✅ 完整支持 |
| Ethereum | eth | ✅ 完整支持 |
| BSC | bsc | ✅ 完整支持 |
| Base | base | ✅ 完整支持 |
| Tron | tron | ✅ 完整支持 |

**链切换功能**：
- 全局链选择器
- 各模块独立链配置
- 跨链数据对比

### 2.9 模块九：RSI 技术指标分析 (v4.0 新增)

**功能描述**：基于 RSI (相对强弱指数) 的技术分析模块

**RSI 计算公式**：
```
RS = 平均上涨幅度 / 平均下跌幅度
RSI = 100 - (100 / (1 + RS))
```

**信号类型**：
| RSI 值 | 信号 | 说明 |
|--------|------|------|
| RSI > 70 | 超买 | 可能即将回调，考虑卖出 |
| RSI < 30 | 超卖 | 可能即将反弹，考虑买入 |
| 30 ≤ RSI ≤ 70 | 中性 | 无明显信号 |

**组合信号**：
- **RSI + 成交量买入**：RSI < 30 + 成交量增加 + 阳线 = 强买入信号
- **RSI + 成交量卖出**：RSI > 70 + 成交量减少 = 潜在顶部信号

**配置参数**：
| 参数 | 默认值 | 说明 |
|------|--------|------|
| RSI_PERIOD | 14 | RSI 计算周期 |
| RSI_OVERBOUGHT | 70 | 超买阈值 |
| RSI_OVERSOLD | 30 | 超卖阈值 |

### 2.10 模块十：庄家检测算法 (v4.0 新增)

**功能描述**：检测庄家操盘行为模式

**检测模式**：

1. **协调买入 (Coordinated Buying)**
   - 多个钱包在短时间窗口内买入
   - 买入金额相似（±20%）
   - 触发条件：≥3 个钱包在 5 分钟内协调买入

2. **对倒洗盘 (Wash Trading)**
   - 卖出后短时间内买回
   - 同一地址或关联地址之间的交易
   - 触发条件：卖出后 10 分钟内买回 ≥80% 数量

3. **拉盘砸盘 (Pump and Dump)**
   - 价格短时间内异常上涨（>50%）
   - 随后大量卖出导致价格暴跌
   - 触发条件：1 小时内涨幅 >50% 后跌幅 >30%

**风险等级**：
| 等级 | 说明 |
|------|------|
| 低 | 未检测到庄家行为 |
| 中 | 检测到 1 种庄家模式 |
| 高 | 检测到 2 种以上庄家模式 |
| 极高 | 检测到明显的拉盘砸盘行为 |

### 2.11 模块十一：聪明钱发现算法 (v4.0 新增)

**功能描述**：自动发现隐藏的聪明钱地址

**发现逻辑**：
1. 分析谁在已知聪明钱之前买入
2. 统计重复出现的早期买入地址
3. 计算成功率和置信度

**候选地址评估**：
| 指标 | 权重 | 说明 |
|------|------|------|
| 早期买入次数 | 30% | 在聪明钱之前买入的次数 |
| 成功率 | 40% | 早期买入后代币上涨的比例 |
| 平均收益 | 20% | 早期买入的平均收益率 |
| 活跃度 | 10% | 交易频率 |

**置信度等级**：
| 置信度 | 说明 |
|--------|------|
| ≥80% | 高置信度，强烈推荐加入聪明钱列表 |
| 60-79% | 中等置信度，建议观察 |
| <60% | 低置信度，需要更多数据验证 |

### 2.12 模块十二：DEX 聚合服务 (v4.0 新增)

**功能描述**：集成多个 DEX 获取最优交易报价

**支持的 DEX**：
| DEX | 链 | 状态 |
|-----|-----|------|
| OKX DEX | 多链 | ✅ |
| 1inch | ETH/BSC/Base | ✅ |

**核心功能**：
1. **最优报价聚合**：从多个 DEX 获取报价，选择最优价格
2. **滑点保护**：自动计算最优滑点设置
3. **Gas 优化**：考虑 Gas 费用的综合最优路径

**API 参数**：
| 参数 | 类型 | 说明 |
|------|------|------|
| chain | string | 链名称 |
| from_token | string | 源代币地址 |
| to_token | string | 目标代币地址 |
| amount | string | 交易数量 (wei) |
| slippage | number | 滑点容忍度 (%) |

**响应字段**：
| 字段 | 说明 |
|------|------|
| best_quote | 最优报价 |
| dex_source | 报价来源 DEX |
| expected_output | 预期获得数量 |
| price_impact | 价格影响 |
| gas_estimate | 预估 Gas 费用 |

### 2.13 模块十三：流动性池分析 (v5.0 新增)

**功能描述**：深度分析代币流动性池，计算滑点和健康度

> 参考文档：擒龙术四 - 庄家流动性分析

**核心指标**：
| 指标 | 计算方式 | 说明 |
|------|----------|------|
| total_liquidity | 池子总价值 | SOL/ETH/BNB + 代币价值 |
| base_reserve | 基础代币数量 | 池子中 SOL/ETH/BNB 的数量 |
| token_reserve | 代币数量 | 池子中代币的数量 |
| price_impact_1k | 1K USD 滑点 | 买入 $1000 的价格影响 |
| price_impact_10k | 10K USD 滑点 | 买入 $10000 的价格影响 |
| health_score | 健康度评分 | 0-100，综合评估池子质量 |

**庄家成本分析**：
```
庄家成本位 = 狙击成本 + 拉盘成本
安全买入点 = 当池子SOL价值 ≈ 庄家总成本时

示例：
- 狙击成本：2W USD
- 拉盘成本：1.2W USD
- 总成本：3.2W USD
- 当池子流动性 = 62K (SOL价值31K) 时，庄家成本与池子持平
- 此时为散户最佳上车点位
```

**流动性变化监控**：
| 事件类型 | 触发条件 | 说明 |
|----------|----------|------|
| 大额添加 | 流动性增加 >20% | 可能有新资金入场 |
| 大额撤出 | 流动性减少 >10% | 警惕跑路风险 |
| 异常波动 | 短时间内多次增减 | 可能在操纵市场 |

**API 端点**：
```
GET  /api/liquidity/{chain}/{token}           # 获取池子流动性数据
GET  /api/liquidity/{chain}/{token}/history   # 流动性历史记录
GET  /api/liquidity/{chain}/{token}/providers # LP 提供者列表
GET  /api/liquidity/alerts                    # 流动性变化预警
POST /api/liquidity/calculate-impact          # 计算指定金额的滑点
```

### 2.14 模块十四：隐世聪明钱发现 (v5.0 新增)

**功能描述**：通过关联分析找出真正的早期买家（隐世高手）

> 参考文档：擒龙术五 - 打新盘的真正秘法

**核心逻辑**：
```
1. 选定已知聪明钱地址 A
2. 找出地址 A 高倍盈利的代币列表 (M1, M2, M3, M4...)
3. 在每个代币中，提取在地址 A 买入之前的所有地址
4. 统计重复出现的地址
5. 重复率高的地址 = 隐世聪明钱

示例：
- M1 中 A 之前买入的地址：B, C, D, E
- M2 中 A 之前买入的地址：C, E, F
- M3 中 A 之前买入的地址：E, H
- M4 中 A 之前买入的地址：E, P
→ 地址 E 在每次都出现，极大概率是 A 监控的聪明钱
```

**发现算法**：
| 步骤 | 操作 | 说明 |
|------|------|------|
| 1 | 选择目标地址 | 选择已知的高胜率聪明钱 |
| 2 | 提取高倍代币 | 筛选该地址盈利 >5x 的代币 |
| 3 | 下载交易记录 | 获取每个代币的早期交易记录 |
| 4 | 提取前置地址 | 找出在目标地址之前买入的地址 |
| 5 | 统计重复率 | 计算每个地址的出现频率 |
| 6 | 验证盈利率 | 验证候选地址的实际盈利情况 |

**候选地址评估**：
| 指标 | 权重 | 说明 |
|------|------|------|
| 关联次数 | 30% | 在多少个代币中出现在目标之前 |
| 关联率 | 25% | 关联次数 / 分析代币总数 |
| 平均盈利 | 25% | 跟随该地址的平均收益 |
| 活跃度 | 20% | 交易频率和最近活跃时间 |

**置信度等级**：
| 关联率 | 置信度 | 建议 |
|--------|--------|------|
| ≥80% | 极高 | 强烈推荐监控，可能是目标的小号或核心信息源 |
| 60-79% | 高 | 推荐监控 |
| 40-59% | 中 | 建议观察 |
| <40% | 低 | 需要更多数据验证 |

**API 端点**：
```
GET  /api/hidden-smart-money/discover/{address}     # 发现指定地址的隐世聪明钱
GET  /api/hidden-smart-money/candidates             # 获取所有候选地址
GET  /api/hidden-smart-money/correlations/{address} # 获取地址关联数据
POST /api/hidden-smart-money/analyze-batch          # 批量分析多个目标地址
GET  /api/hidden-smart-money/leaderboard            # 隐世聪明钱排行榜
```

### 2.15 模块十五：DEV 信誉系统 (v5.0 新增)

**功能描述**：追踪代币部署者历史，识别跑路模式

> 参考文档：擒龙术四 - 庄家坐庄全流程

**DEV 分析维度**：
| 维度 | 说明 | 风险判断 |
|------|------|----------|
| 部署数量 | 历史部署代币总数 | >10 个需警惕 |
| 成功率 | 代币达到 100K MC 的比例 | <10% 为低质量 DEV |
| 跑路数量 | 归零代币数量 | >50% 为高风险 |
| 平均存活时间 | 代币从发射到归零的平均时间 | <24h 为快速跑路型 |
| 初始流动性 | 平均添加的初始流动性 | <5K 为低成本试探 |
| 筹码分配 | DEV 及关联地址持仓比例 | >30% 为高控盘 |

**DEV 类型分类**：
| 类型 | 特征 | 风险等级 |
|------|------|----------|
| 优质 DEV | 成功率 >30%，无跑路记录 | 低 |
| 普通 DEV | 成功率 10-30%，少量跑路 | 中 |
| 连续发盘者 | 部署 >10 个，成功率 <10% | 高 |
| 跑路专业户 | 跑路率 >50%，平均存活 <24h | 极高 |
| 新 DEV | 首次部署，无历史记录 | 未知 |

**信誉评分算法**：
```
信誉分 = 成功率权重(40) + 存活时间权重(25) + 流动性权重(20) + 社区反馈(15)

评分范围：-100 到 100
- 正分：信誉良好
- 零分：中性/新DEV
- 负分：信誉差
```

**API 端点**：
```
GET  /api/deployer/{chain}/{address}           # 获取 DEV 分析报告
GET  /api/deployer/{chain}/{address}/tokens    # 获取 DEV 部署的所有代币
GET  /api/deployer/{chain}/{address}/timeline  # DEV 活动时间线
GET  /api/deployer/blacklist                   # 黑名单 DEV 列表
GET  /api/deployer/whitelist                   # 白名单 DEV 列表
POST /api/deployer/report                      # 举报可疑 DEV
```

### 2.16 模块十六：筹码分布分析 (v5.0 新增)

**功能描述**：分析代币筹码分布，追踪庄家持仓

> 参考文档：擒龙术三 - 庄家画像描述

**筹码分析维度**：
| 维度 | 说明 | 健康标准 |
|------|------|----------|
| Top10 持仓 | 前10地址总持仓比例 | <50% 为健康 |
| Top50 持仓 | 前50地址总持仓比例 | <70% 为健康 |
| 钱包集群 | 关联钱包的总持仓 | <30% 为健康 |
| DEV 持仓 | DEV 及关联地址持仓 | <10% 为健康 |
| 锁定筹码 | LP 锁定 + 合约锁定 | >30% 为安全 |

**庄家筹码追踪**：
```
庄家筹码识别：
1. 最早期狙击地址（开盘前3分钟内买入）
2. 大额持仓地址（持仓 >2%）
3. 关联地址集群（资金来源相同）
4. 异常交易模式（对倒、洗盘）

庄家动向判断：
- 排名上升 = 前面地址在出货
- 排名下降 = 有新资金入场
- 持仓不变 = 庄家在观望
```

**洗盘 vs 砸盘判断**：
| 行为 | 洗盘特征 | 砸盘特征 |
|------|----------|----------|
| 筹码流向 | 卖出后短时间买回 | 卖出后不再买回 |
| 价格影响 | 价格快速恢复 | 价格持续下跌 |
| 成交量 | 放量后缩量 | 持续放量 |
| 持仓变化 | 总持仓基本不变 | 总持仓明显减少 |

**API 端点**：
```
GET  /api/chips/{chain}/{token}                # 获取筹码分布
GET  /api/chips/{chain}/{token}/clusters       # 获取钱包集群分析
GET  /api/chips/{chain}/{token}/whale-moves    # 巨鲸动向追踪
GET  /api/chips/{chain}/{token}/flow           # 筹码流向分析
POST /api/chips/detect-wash-trading            # 检测洗盘行为
```

### 2.17 模块十七：实时 WebSocket 监控 (v5.0 新增)

**功能描述**：实时推送链上事件和交易信号

**WebSocket 频道**：
| 频道 | 说明 | 数据内容 |
|------|------|----------|
| `new_tokens` | 新代币发射 | 代币信息、初始流动性、DEV 信息 |
| `liquidity_changes` | 流动性变化 | 池子地址、变化金额、变化比例 |
| `smart_money_trades` | 聪明钱交易 | 地址、代币、金额、方向 |
| `whale_alerts` | 巨鲸预警 | 大额交易、大额转账 |
| `technical_signals` | 技术信号 | RSI 信号、成交量异常 |
| `market_maker_alerts` | 庄家预警 | 检测到的庄家行为 |

**订阅示例**：
```javascript
// 连接 WebSocket
const ws = new WebSocket('ws://localhost:3000/ws');

// 订阅频道
ws.send(JSON.stringify({
  action: 'subscribe',
  channels: ['new_tokens', 'smart_money_trades'],
  chains: ['sol', 'bsc', 'eth']
}));

// 接收消息
ws.onmessage = (event) => {
  const data = JSON.parse(event.data);
  console.log(data.channel, data.payload);
};
```

**消息格式**：
```json
{
  "channel": "new_tokens",
  "chain": "sol",
  "timestamp": "2026-01-27T10:30:00Z",
  "payload": {
    "token_address": "...",
    "symbol": "MEME",
    "initial_liquidity": 50000,
    "dev_address": "...",
    "dev_reputation": 75
  }
}
```

### 2.18 模块十八：策略回测系统 (v5.0 新增)

**功能描述**：基于历史数据回测交易策略

**支持的策略类型**：
| 策略 | 说明 | 参数 |
|------|------|------|
| RSI 抄底 | RSI < 30 买入，RSI > 70 卖出 | 周期、阈值 |
| 聪明钱跟单 | 跟随聪明钱买入 | 延迟时间、止盈止损 |
| 新币狙击 | 新币发射后快速买入 | 流动性阈值、持有时间 |
| 庄家跟踪 | 跟随庄家成本位买入 | 成本计算方式 |

**回测指标**：
| 指标 | 说明 |
|------|------|
| 总收益率 | 策略总收益 / 初始资金 |
| 胜率 | 盈利交易数 / 总交易数 |
| 盈亏比 | 平均盈利 / 平均亏损 |
| 最大回撤 | 最大亏损幅度 |
| 夏普比率 | 风险调整后收益 |

**API 端点**：
```
POST /api/backtest/run                         # 运行回测
GET  /api/backtest/results/{id}                # 获取回测结果
GET  /api/backtest/history                     # 回测历史记录
POST /api/backtest/optimize                    # 参数优化
```

### 2.19 模块十九：注意力经济量化 (v5.0 新增)

**功能描述**：量化 Meme 的叙事强度和传播热度，建立"判断叙事准确度"的优势

> 参考文档：Meme 市场优势建立逻辑分析 - 注意力经济

**核心维度**：
| 维度 | 数据来源 | 说明 |
|------|----------|------|
| 社交媒体热度 | X/Twitter、TikTok (预留接口) | 讨论数量、情绪倾向、趋势话题 |
| 内部查询热度 | 平台搜索、AI分析请求 | 用户对代币的关注度 |
| 叙事评估 | Grok AI | 叙事吸引力和持续性评估 |

**热度指标计算**：
| 指标 | 计算方式 | 权重 |
|------|----------|------|
| social_score | 社交媒体讨论量 + 情绪分数 | 40% |
| internal_score | 搜索次数 + AI分析请求次数 | 30% |
| narrative_score | AI 叙事评估分数 | 30% |
| attention_score | 综合注意力分数 | 100% |

**叙事评估维度**：
- 叙事类型：短期热点 / 中期趋势 / 长期叙事
- 吸引力评估：是否有机会吸引广泛注意力
- 对比分析：与历史相似叙事的估值、K线对比

**API 端点**：
```
GET  /api/attention/{chain}/{token}           # 获取代币注意力指标
GET  /api/attention/{chain}/{token}/history   # 注意力历史趋势
GET  /api/attention/trending                  # 注意力上升最快的代币
POST /api/attention/narrative                 # AI 叙事评估
GET  /api/attention/internal-stats            # 内部查询热度统计
```

### 2.20 模块二十：安全边际评分系统 (v5.0 新增)

**功能描述**：将"找庄"逻辑转化为具体的安全边际评分，提供可执行的买入建议

> 参考文档：Meme 市场优势建立逻辑分析 - 分析筹码的准确度

**安全边际计算**：
| 因素 | 权重 | 说明 |
|------|------|------|
| 庄家成本位 | 35% | 当前价格 vs 庄家成本 |
| 筹码集中度 | 25% | Top10/Top50 持仓比例 |
| 流动性深度 | 20% | 池子深度和滑点 |
| DEV 信誉 | 20% | 部署者历史信誉 |

**安全边际等级**：
| 等级 | 分数范围 | 建议 |
|------|----------|------|
| 极佳 | 80-100 | 强烈推荐买入，风险极低 |
| 良好 | 60-79 | 推荐买入，风险可控 |
| 中等 | 40-59 | 谨慎买入，注意仓位 |
| 较差 | 20-39 | 不推荐买入，风险较高 |
| 危险 | 0-19 | 避免买入，风险极高 |

**买入点位建议**：
- 最佳买入点：当前价格 ≤ 庄家成本位
- 安全买入点：当前价格 ≤ 庄家成本位 × 1.5
- 风险买入点：当前价格 > 庄家成本位 × 2

**API 端点**：
```
GET  /api/safety-margin/{chain}/{token}       # 获取安全边际评分
GET  /api/safety-margin/{chain}/{token}/advice # 获取买入建议
GET  /api/safety-margin/opportunities         # 安全边际最佳的代币列表
```

---

## 三、技术架构

### 3.1 技术栈
| 层级 | 技术 | 说明 |
|------|------|------|
| 前端 | Rust + Leptos (WASM) | 单仓库 Rust 技术栈 |
| 后端 | Rust + Actix-web | 高并发 API / WebSocket 服务 |
| 数据库 | SQLite + SQLx | 类型安全查询，轻量部署 |
| AI | Grok API | 智能分析报告生成 |
| 缓存 | 内存缓存 + 结构化 TTL | 减少上游 API 调用 |
| 定时任务 | Tokio interval / 异步任务 | 定时扫描与计算任务 |
| 实时通信 | WebSocket | 信号推送 |
| HTTP 客户端 | Reqwest (Rustls) | 统一 HTTP 调用与 TLS 方案 |
| 数据分析 | Rust 算法模块 | 趋势/技术/流动性/回测分析 |

### 3.2 数据层优化方案

**数据分层策略**：
| 层级 | 技术 | 数据类型 | 说明 |
|------|------|----------|------|
| 热数据层 | Redis | 实时信号、缓存 | 高频读写，毫秒级响应 |
| 温数据层 | SQLite | 地址、代币、评分 | 中频读写，秒级响应 |
| 冷数据层 | 文件/归档 | 历史K线、回测数据 | 低频读取，批量处理 |

**SQLite 优化建议**：
- 所有查询字段建立索引
- 写入操作集中在后台定时任务
- 使用 WAL 模式提升并发性能
- 定期 VACUUM 优化数据库大小

**迁移预案**：
- 短期：SQLite + Redis 缓存
- 中期：PostgreSQL (复杂查询)
- 长期：ClickHouse (时序数据分析)

### 3.3 数据源
- **GMGN API**：钱包数据、交易数据、代币信息、趋势数据
- **Grok API**：AI 分析报告生成
- **现有 CSV**：地址标签库

### 3.4 文件结构
```
.
├── Cargo.toml                     # Rust workspace
├── PRD.md                         # 产品需求文档
├── crates/
│   ├── common/                    # 共享类型定义
│   ├── db/                        # SQLx 仓库层与模型
│   ├── core/                      # 算法与业务引擎
│   ├── server/                    # Actix API / WS 服务
│   └── frontend/                  # Leptos 前端 (WASM)
├── static/                        # 前端构建产物
├── tests/                         # 集成测试
├── scripts/                       # 辅助脚本
└── data/                          # SQLite 数据与运行文件
```

---

## 四、API 接口设计

### 4.1 地址相关
```
GET  /api/addresses              # 获取地址列表
GET  /api/addresses/top          # Top 聪明钱排行
GET  /api/addresses/:addr        # 获取地址详情
POST /api/addresses/scan         # 批量扫描地址
POST /api/addresses/filter       # 筛选地址
GET  /api/addresses/search       # 搜索地址
```

### 4.2 代币相关
```
GET  /api/tokens/:addr           # 代币分析
GET  /api/tokens/:addr/risk      # 风险评估
GET  /api/tokens/:addr/holders   # 持仓分布
GET  /api/tokens/:addr/advice    # 买入建议
```

### 4.3 AI 信号相关 (新增)
```
GET  /api/ai/signals             # 获取 AI 信号列表
POST /api/ai/analyze             # AI 分析代币
GET  /api/ai/report/:addr        # 获取代币 AI 报告
POST /api/ai/narrative           # 生成叙事总结
POST /api/ai/analyze-hot         # 批量分析热门代币
GET  /api/ai/stats               # AI 信号统计
```

### 4.4 监控相关
```
GET  /api/monitor/watchlist      # 监控列表
POST /api/monitor/add            # 添加监控
DELETE /api/monitor/:addr        # 移除监控
GET  /api/monitor/signals        # 最新信号
POST /api/monitor/scan           # 手动触发扫描
WS   /ws/signals                 # 实时信号推送
```

### 4.5 统计与导出
```
GET  /api/stats                  # 获取统计数据
GET  /api/export/addresses       # 导出地址数据 (CSV)
```

### 4.6 趋势分析相关 (新增)
```
GET  /api/trending/tokens        # 获取趋势代币列表
GET  /api/trending/aggregate     # 多时间框架聚合分析
GET  /api/trending/chart-data    # 获取图表数据
POST /api/trending/filter        # 自定义筛选条件
```

### 4.7 新代币发现相关 (新增)
```
GET  /api/discovery/new-pairs    # 获取新交易对
GET  /api/discovery/pump         # Pump.Fun 代币进度
GET  /api/discovery/sniped       # 被狙击的代币
GET  /api/discovery/hot          # 热门新代币
```

### 4.8 多链相关 (新增)
```
GET  /api/chains                 # 获取支持的链列表
GET  /api/chains/:chain/tokens   # 获取指定链的代币
GET  /api/chains/:chain/wallets  # 获取指定链的钱包
POST /api/chains/switch          # 切换当前链
```

### 4.9 技术分析相关 (v4.0 新增)
```
GET  /api/technical/{chain}/{address}    # 获取代币技术分析 (RSI等)
GET  /api/technical/signals              # 获取技术信号列表
POST /api/technical/calculate            # 计算指定代币的技术指标
```

### 4.10 庄家检测相关 (v4.0 新增)
```
GET  /api/market-maker/detect/{chain}/{address}  # 检测代币庄家行为
GET  /api/market-maker/patterns                  # 获取庄家模式列表
GET  /api/market-maker/history/{chain}/{address} # 获取历史检测记录
```

### 4.11 聪明钱发现相关 (v4.0 新增)
```
GET  /api/smart-money/discover           # 发现新的聪明钱候选
GET  /api/smart-money/candidates         # 获取候选地址列表
POST /api/smart-money/verify/{address}   # 验证候选地址
POST /api/smart-money/promote/{address}  # 将候选提升为聪明钱
```

### 4.12 DEX 聚合相关 (v4.0 新增)
```
POST /api/dex/quote                      # 获取最优报价
GET  /api/dex/routes/{chain}             # 获取可用交易路由
GET  /api/dex/tokens/{chain}             # 获取支持的代币列表
POST /api/dex/swap                       # 执行交易 (需要签名)
```

---

## 五、数据库设计

### 5.1 addresses 表
```sql
CREATE TABLE addresses (
  address TEXT PRIMARY KEY,
  label TEXT,
  tags TEXT,
  category TEXT,
  realized_profit REAL,
  win_rate REAL,
  trade_count INTEGER,
  score REAL,
  grade TEXT,
  is_watching INTEGER,
  ...
);
```

### 5.2 ai_signals 表 (新增)
```sql
CREATE TABLE ai_signals (
  id INTEGER PRIMARY KEY,
  token_address TEXT UNIQUE,
  token_name TEXT,
  token_symbol TEXT,
  price REAL,
  market_cap REAL,
  risk_score REAL,
  risk_level TEXT,
  warnings TEXT,
  ai_report TEXT,
  narrative TEXT,
  dev_holding_percent REAL,
  insider_percent REAL,
  same_source_count INTEGER,
  kol_count INTEGER,
  ...
);
```

### 5.3 signals 表
```sql
CREATE TABLE signals (
  id INTEGER PRIMARY KEY,
  type TEXT,
  address TEXT,
  token_address TEXT,
  action TEXT,
  amount REAL,
  importance INTEGER,
  ...
);
```

### 5.4 trending_tokens 表 (新增)
```sql
CREATE TABLE trending_tokens (
  id INTEGER PRIMARY KEY,
  chain TEXT,
  address TEXT UNIQUE,
  symbol TEXT,
  avg_price REAL,
  avg_volume REAL,
  median_market_cap REAL,
  consistency_count INTEGER,
  avg_price_change REAL,
  last_updated TIMESTAMP,
  ...
);
```

### 5.5 new_tokens 表 (新增)
```sql
CREATE TABLE new_tokens (
  id INTEGER PRIMARY KEY,
  chain TEXT,
  address TEXT UNIQUE,
  symbol TEXT,
  name TEXT,
  price REAL,
  market_cap REAL,
  liquidity REAL,
  holder_count INTEGER,
  is_honeypot INTEGER,
  is_open_source INTEGER,
  renounced INTEGER,
  pump_progress REAL,
  sniper_count INTEGER,
  discovered_at TIMESTAMP,
  ...
);
```

### 5.6 technical_signals 表 (v4.0 新增)
```sql
CREATE TABLE technical_signals (
  id TEXT PRIMARY KEY,
  chain TEXT NOT NULL,
  token_address TEXT NOT NULL,
  signal_type TEXT NOT NULL,        -- rsi_oversold_buy, rsi_overbought_sell, rsi_volume_buy, rsi_volume_sell
  rsi_value REAL NOT NULL,
  volume_change REAL,
  price_change REAL,
  strength TEXT NOT NULL,           -- weak, moderate, strong, very_strong
  confidence REAL NOT NULL,
  created_at TEXT NOT NULL,
  UNIQUE(token_address, chain, signal_type, created_at)
);
```

### 5.7 market_maker_detections 表 (v4.0 新增)
```sql
CREATE TABLE market_maker_detections (
  id TEXT PRIMARY KEY,
  chain TEXT NOT NULL,
  token_address TEXT NOT NULL,
  pattern_type TEXT NOT NULL,       -- coordinated_buying, wash_trading, pump_and_dump
  severity TEXT NOT NULL,           -- low, medium, high, critical
  involved_wallets TEXT NOT NULL,   -- JSON array of wallet addresses
  evidence TEXT NOT NULL,           -- JSON object with detection details
  detected_at TEXT NOT NULL,
  UNIQUE(token_address, chain, pattern_type, detected_at)
);
```

### 5.8 smart_money_candidates 表 (v4.0 新增)
```sql
CREATE TABLE smart_money_candidates (
  id TEXT PRIMARY KEY,
  address TEXT NOT NULL UNIQUE,
  chain TEXT NOT NULL,
  early_buy_count INTEGER NOT NULL DEFAULT 0,
  success_rate REAL NOT NULL DEFAULT 0,
  avg_profit REAL NOT NULL DEFAULT 0,
  confidence REAL NOT NULL DEFAULT 0,
  status TEXT NOT NULL DEFAULT 'candidate',  -- candidate, verified, promoted, rejected
  discovered_at TEXT NOT NULL,
  verified_at TEXT,
  promoted_at TEXT
);
```

### 5.9 price_history 表 (v4.0 新增)
```sql
CREATE TABLE price_history (
  id TEXT PRIMARY KEY,
  chain TEXT NOT NULL,
  token_address TEXT NOT NULL,
  price_usd REAL NOT NULL,
  volume_24h REAL NOT NULL,
  market_cap REAL,
  timestamp TEXT NOT NULL,
  UNIQUE(token_address, chain, timestamp)
);
CREATE INDEX idx_price_history_token ON price_history(token_address, chain);
CREATE INDEX idx_price_history_timestamp ON price_history(timestamp DESC);
```

### 5.10 liquidity_pools 表 (v5.0 新增)
```sql
CREATE TABLE liquidity_pools (
  id TEXT PRIMARY KEY,
  chain TEXT NOT NULL,
  token_address TEXT NOT NULL,
  pool_address TEXT NOT NULL,
  dex TEXT NOT NULL,                    -- raydium, pancakeswap, uniswap
  total_liquidity_usd REAL NOT NULL,
  base_reserve REAL NOT NULL,           -- SOL/ETH/BNB 数量
  token_reserve REAL NOT NULL,          -- 代币数量
  price_impact_1k REAL,                 -- $1K 滑点
  price_impact_10k REAL,                -- $10K 滑点
  health_score INTEGER,                 -- 0-100
  updated_at TEXT NOT NULL,
  UNIQUE(pool_address, chain)
);
CREATE INDEX idx_liquidity_token ON liquidity_pools(token_address, chain);
```

### 5.11 liquidity_history 表 (v5.0 新增)
```sql
CREATE TABLE liquidity_history (
  id TEXT PRIMARY KEY,
  chain TEXT NOT NULL,
  pool_address TEXT NOT NULL,
  total_liquidity_usd REAL NOT NULL,
  base_reserve REAL NOT NULL,
  token_reserve REAL NOT NULL,
  change_percent REAL,                  -- 相比上一条记录的变化
  event_type TEXT,                      -- add, remove, swap
  timestamp TEXT NOT NULL
);
CREATE INDEX idx_liquidity_history_pool ON liquidity_history(pool_address, chain);
CREATE INDEX idx_liquidity_history_time ON liquidity_history(timestamp DESC);
```

### 5.12 hidden_smart_money 表 (v5.0 新增)
```sql
CREATE TABLE hidden_smart_money (
  id TEXT PRIMARY KEY,
  address TEXT NOT NULL,
  chain TEXT NOT NULL,
  discovered_from TEXT NOT NULL,        -- 从哪个聪明钱发现的
  correlation_count INTEGER NOT NULL,   -- 关联次数
  tokens_analyzed INTEGER NOT NULL,     -- 分析的代币数
  correlation_rate REAL NOT NULL,       -- 关联率
  avg_profit_rate REAL,                 -- 平均收益率
  confidence_score INTEGER NOT NULL,    -- 置信度 0-100
  status TEXT DEFAULT 'candidate',      -- candidate, verified, promoted
  discovered_at TEXT NOT NULL,
  last_updated TEXT NOT NULL,
  UNIQUE(address, chain, discovered_from)
);
CREATE INDEX idx_hidden_sm_confidence ON hidden_smart_money(confidence_score DESC);
```

### 5.13 deployer_reputation 表 (v5.0 新增)
```sql
CREATE TABLE deployer_reputation (
  id TEXT PRIMARY KEY,
  address TEXT NOT NULL,
  chain TEXT NOT NULL,
  total_deployments INTEGER DEFAULT 0,
  successful_tokens INTEGER DEFAULT 0,  -- 达到 100K MC 的代币数
  rug_pulls INTEGER DEFAULT 0,          -- 归零代币数
  avg_initial_liquidity REAL,           -- 平均初始流动性
  avg_survival_hours REAL,              -- 平均存活时间(小时)
  reputation_score INTEGER DEFAULT 0,   -- -100 到 100
  dev_type TEXT,                        -- quality, normal, serial, rugger, new
  is_blacklisted INTEGER DEFAULT 0,
  is_whitelisted INTEGER DEFAULT 0,
  first_seen TEXT NOT NULL,
  last_updated TEXT NOT NULL,
  UNIQUE(address, chain)
);
CREATE INDEX idx_deployer_reputation ON deployer_reputation(reputation_score DESC);
CREATE INDEX idx_deployer_blacklist ON deployer_reputation(is_blacklisted);
```

### 5.14 chips_distribution 表 (v5.0 新增)
```sql
CREATE TABLE chips_distribution (
  id TEXT PRIMARY KEY,
  chain TEXT NOT NULL,
  token_address TEXT NOT NULL,
  snapshot_time TEXT NOT NULL,
  top10_percent REAL NOT NULL,          -- Top10 持仓比例
  top50_percent REAL NOT NULL,          -- Top50 持仓比例
  cluster_percent REAL,                 -- 钱包集群持仓比例
  dev_percent REAL,                     -- DEV 持仓比例
  locked_percent REAL,                  -- 锁定筹码比例
  whale_count INTEGER,                  -- 巨鲸数量 (>2%)
  holder_count INTEGER,                 -- 总持有者数
  UNIQUE(token_address, chain, snapshot_time)
);
CREATE INDEX idx_chips_token ON chips_distribution(token_address, chain);
```

### 5.15 wallet_clusters 表 (v5.0 新增)
```sql
CREATE TABLE wallet_clusters (
  id TEXT PRIMARY KEY,
  chain TEXT NOT NULL,
  token_address TEXT NOT NULL,
  cluster_id TEXT NOT NULL,             -- 集群标识
  wallet_addresses TEXT NOT NULL,       -- JSON 数组
  total_holding_percent REAL NOT NULL,
  funding_source TEXT,                  -- 资金来源地址
  is_suspected_mm INTEGER DEFAULT 0,    -- 是否疑似庄家
  detected_at TEXT NOT NULL
);
CREATE INDEX idx_clusters_token ON wallet_clusters(token_address, chain);
```

### 5.16 backtest_results 表 (v5.0 新增)
```sql
CREATE TABLE backtest_results (
  id TEXT PRIMARY KEY,
  strategy_name TEXT NOT NULL,
  strategy_params TEXT NOT NULL,        -- JSON 参数
  chain TEXT NOT NULL,
  start_date TEXT NOT NULL,
  end_date TEXT NOT NULL,
  initial_capital REAL NOT NULL,
  final_capital REAL NOT NULL,
  total_return REAL NOT NULL,           -- 总收益率
  win_rate REAL NOT NULL,               -- 胜率
  profit_factor REAL,                   -- 盈亏比
  max_drawdown REAL,                    -- 最大回撤
  sharpe_ratio REAL,                    -- 夏普比率
  total_trades INTEGER NOT NULL,
  winning_trades INTEGER NOT NULL,
  losing_trades INTEGER NOT NULL,
  created_at TEXT NOT NULL
);
CREATE INDEX idx_backtest_strategy ON backtest_results(strategy_name);
```

### 5.17 attention_metrics 表 (v5.0 新增)
```sql
CREATE TABLE attention_metrics (
  id TEXT PRIMARY KEY,
  chain TEXT NOT NULL,
  token_address TEXT NOT NULL,
  social_score REAL DEFAULT 0,
  internal_score REAL DEFAULT 0,
  narrative_score REAL DEFAULT 0,
  attention_score REAL DEFAULT 0,
  narrative_type TEXT,              -- short_term, mid_term, long_term
  search_count INTEGER DEFAULT 0,
  ai_request_count INTEGER DEFAULT 0,
  updated_at TEXT NOT NULL,
  UNIQUE(token_address, chain)
);
CREATE INDEX idx_attention_score ON attention_metrics(attention_score DESC);
```

### 5.18 safety_margin_scores 表 (v5.0 新增)
```sql
CREATE TABLE safety_margin_scores (
  id TEXT PRIMARY KEY,
  chain TEXT NOT NULL,
  token_address TEXT NOT NULL,
  safety_score INTEGER NOT NULL,    -- 0-100
  safety_level TEXT NOT NULL,       -- excellent, good, medium, poor, danger
  mm_cost_position REAL,            -- 庄家成本位
  current_vs_cost REAL,             -- 当前价格/庄家成本
  buy_advice TEXT,                  -- best, safe, risky, avoid
  calculated_at TEXT NOT NULL,
  UNIQUE(token_address, chain)
);
CREATE INDEX idx_safety_score ON safety_margin_scores(safety_score DESC);
```

---

## 六、实现计划

### Phase 1: 核心基础 ✅
- [x] 地址评分算法
- [x] 代币风险算法
- [x] GMGN API 服务封装
- [x] 数据库服务

### Phase 2: 后端服务 ✅
- [x] Express 服务器
- [x] SQLite 数据库
- [x] API 路由
- [x] 批量扫描脚本

### Phase 3: 前端界面 ✅
- [x] 仪表盘主页
- [x] 地址筛选器页面
- [x] 代币分析页面
- [x] 实时监控页面

### Phase 4: 监控功能 ✅
- [x] 定时扫描任务
- [x] WebSocket 实时推送
- [x] 信号过滤逻辑

### Phase 5: 优化完善 ✅
- [x] 缓存优化
- [x] 错误处理
- [x] 导出功能

### Phase 6: AI 信号系统 ✅
- [x] Grok API 服务封装
- [x] 链上数据分析服务
- [x] AI 信号引擎
- [x] AI 信号 API 接口
- [x] AI 信号前端页面

### Phase 7: 多链与趋势分析 (新增 - TODO)
- [ ] 多链支持架构重构
- [ ] 趋势聚合算法实现
- [ ] 多时间框架分析模块
- [ ] 趋势分析前端页面
- [ ] 趋势可视化图表

### Phase 8: 新代币发现 (新增 - TODO)
- [ ] 新交易对监控模块
- [ ] Pump.Fun 代币进度监控
- [ ] 狙击信号检测
- [ ] 新代币发现前端页面

### Phase 9: 待优化 (TODO)
- [ ] GMGN API 403 问题修复 (使用 tls-client)
- [ ] 社媒数据集成 (Twitter API)
- [ ] Telegram Bot 通知
- [ ] 更多数据源集成 (DexScreener 等)

### Phase 10: 技术指标与庄家检测 (v4.0 新增 - TODO)
- [ ] RSI 技术指标计算模块
- [ ] RSI + 成交量组合信号
- [ ] 庄家检测算法 (协调买入、对倒洗盘、拉盘砸盘)
- [ ] 庄家检测 API 接口
- [ ] 技术信号前端展示

### Phase 11: 聪明钱发现 (v4.0 新增 - TODO)
- [ ] 聪明钱发现算法
- [ ] 候选地址评估系统
- [ ] 自动验证和提升机制
- [ ] 聪明钱发现 API 接口

### Phase 12: DEX 聚合服务 (v4.0 新增 - TODO)
- [ ] OKX DEX SDK 集成
- [ ] 1inch API 集成
- [ ] 多源报价聚合器
- [ ] DEX 聚合 API 接口
- [ ] 交易执行功能 (可选)

### Phase 13: 流动性池分析 (v5.0 新增 - TODO)
- [ ] 流动性分析算法 (`liquidity_analyzer.rs`)
- [ ] 池子深度计算
- [ ] 滑点估算模块
- [ ] 流动性健康度评分
- [ ] 庄家成本位计算
- [ ] 流动性监控引擎 (`liquidity_monitor.rs`)
- [ ] 流动性变化预警
- [ ] 流动性 API 接口

### Phase 14: 隐世聪明钱发现 (v5.0 新增 - TODO)
- [ ] 关联分析算法 (`correlation_analyzer.rs`)
- [ ] 早期买家提取模块
- [ ] 重复率统计
- [ ] 置信度计算
- [ ] 隐世聪明钱排行榜
- [ ] 批量分析功能
- [ ] 隐世聪明钱 API 接口

### Phase 15: DEV 信誉系统 (v5.0 新增 - TODO)
- [ ] DEV 分析算法 (`deployer_analyzer.rs`)
- [ ] 部署历史追踪
- [ ] 跑路模式识别
- [ ] 信誉评分算法
- [ ] DEV 黑白名单
- [ ] DEV 信誉 API 接口

### Phase 16: 筹码分布分析 (v5.0 新增 - TODO)
- [ ] 筹码分析算法 (`chips_analyzer.rs`)
- [ ] 钱包集群检测
- [ ] 庄家筹码追踪
- [ ] 洗盘/砸盘判断
- [ ] 筹码流向分析
- [ ] 筹码分析 API 接口

### Phase 17: 实时 WebSocket 监控 (v5.0 新增 - TODO)
- [ ] WebSocket 服务增强
- [ ] 多频道订阅系统
- [ ] 新币发射实时推送
- [ ] 流动性变化推送
- [ ] 聪明钱交易推送
- [ ] 巨鲸预警推送
- [ ] 前端 WebSocket 集成

### Phase 18: 策略回测系统 (v5.0 新增 - TODO)
- [ ] 回测引擎 (`backtesting.rs`)
- [ ] 历史数据存储
- [ ] RSI 抄底策略回测
- [ ] 聪明钱跟单策略回测
- [ ] 新币狙击策略回测
- [ ] 回测报告生成
- [ ] 参数优化功能

### Phase 19: 注意力经济量化 (v5.0 新增 - TODO)
- [ ] 注意力指标数据模型
- [ ] 内部查询热度统计 (API网关日志)
- [ ] AI 叙事评估 Prompt 优化
- [ ] 社交媒体接口预留 (Twitter/TikTok)
- [ ] 注意力趋势分析
- [ ] 注意力 API 接口

### Phase 20: 安全边际评分系统 (v5.0 新增 - TODO)
- [ ] 安全边际计算算法
- [ ] 庄家成本位整合
- [ ] 买入点位建议生成
- [ ] 安全边际排行榜
- [ ] 安全边际 API 接口

---

## 七、配置说明

### 7.1 Grok API 配置
```javascript
// config.js
grok: {
  baseUrl: 'https://tuzi-api.apifox.cn',
  apiKey: 'sk-xxx',
  model: 'grok-3',
  timeout: 60000
}
```

### 7.2 环境变量
```
PORT=3000
HOST=localhost
GROK_API_URL=https://tuzi-api.apifox.cn
GROK_API_KEY=sk-xxx
GROK_MODEL=grok-3

# v4.0 新增配置
OKX_DEX_API_KEY=
OKX_DEX_SECRET_KEY=
OKX_DEX_PASSPHRASE=
ONEINCH_API_KEY=

# RSI 配置
RSI_PERIOD=14
RSI_OVERBOUGHT=70
RSI_OVERSOLD=30

# 庄家检测配置
MM_TIME_WINDOW_SECONDS=300
MM_MIN_COORDINATED_WALLETS=3
MM_WASH_TRADE_THRESHOLD=0.8
MM_PUMP_DUMP_PRICE_THRESHOLD=0.5

# 聪明钱发现配置
SM_LOOKBACK_HOURS=168
SM_MIN_EARLY_BUYS=3
SM_MIN_SUCCESS_RATE=0.6
```

---

## 八、使用说明

### 8.1 启动服务
```bash
npm install
node server.js
```

### 8.2 导入地址数据
```bash
node scripts/import-csv.js final_merged_results.csv
```

### 8.3 访问界面
打开浏览器访问 http://localhost:3000

---

## 九、风险提示

本工具仅供学习和研究使用，不构成任何投资建议。加密货币投资具有高风险，请谨慎决策。

---

## 附录 A：GMGN API 端点完整参考 (新增)

> 基于 gmgnai-wrapper、GMGN-API、Smart_Money_Follower、gmgn-TrendingAnalyzer 仓库分析整理

### A.1 代币相关 API

| 端点 | 方法 | 说明 |
|------|------|------|
| `/api/v1/mutil_window_token_info` | POST | 批量获取代币信息 |
| `/defi/quotation/v1/tokens/{chain}/{address}` | GET | 获取单个代币详情 |
| `/defi/quotation/v1/sol/tokens/realtime_token_price` | GET | 获取代币实时 USD 价格 |
| `/defi/quotation/v1/tokens/top_buyers/{chain}/{address}` | GET | 获取代币 Top 买家 |
| `/defi/quotation/v1/tokens/security/{chain}/{address}` | GET | 获取代币安全信息 |
| `/vas/api/v1/token_traders/{chain}/{address}` | GET | 获取代币 Top 交易者 |
| `/vas/api/v1/token_holders/{chain}/{address}` | GET | 获取代币 Top 持有者 |

### A.2 趋势排行 API

| 端点 | 方法 | 说明 |
|------|------|------|
| `/defi/quotation/v1/rank/{chain}/swaps/{timeframe}` | GET | 趋势代币排行 |

**参数说明**：
- `chain`: eth, bsc, base, sol, tron
- `timeframe`: 1m, 5m, 1h, 6h, 24h
- `orderby`: open_timestamp, liquidity, marketcap, bluechip_owner_percentage, holder_count, smartmoney, swaps, volume, price, change1m, change5m, change1h
- `direction`: asc, desc
- `filters[]`: not_honeypot, verified, renounced

### A.3 钱包相关 API

| 端点 | 方法 | 说明 |
|------|------|------|
| `/defi/quotation/v1/rank/{chain}/wallets/{timeframe}` | GET | 趋势钱包排行 |
| `/defi/quotation/v1/smartmoney/{chain}/walletNew/{address}` | GET | 钱包详细信息 |
| `/v1/rank/{chain}/wallets/{address}/unique_token_7d` | GET | 钱包代币分布 |

**钱包标签 (walletTag)**：
- `pump_smart`: Pump.Fun 聪明钱
- `smart_degen`: 聪明钱
- `reowned`: KOL/VC/Influencer
- `snipe_bot`: 狙击机器人

### A.4 新代币发现 API

| 端点 | 方法 | 说明 |
|------|------|------|
| `/defi/quotation/v1/pairs/{chain}/new_pairs` | GET | 新交易对 |
| `/defi/quotation/v1/rank/{chain}/pump` | GET | Pump.Fun 代币进度 |
| `/defi/quotation/v1/signals/{chain}/snipe_new` | GET | 狙击信号 |

### A.5 其他 API

| 端点 | 方法 | 说明 |
|------|------|------|
| `/api/v1/gas_price/{chain}` | GET | Gas 费用 |
| `/defi/quotation/v1/chains/{chain}/gas_price` | GET | Gas 费用 (备用) |

### A.6 API 响应字段说明

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | Integer | 代币唯一标识 |
| `chain` | String | 区块链网络 |
| `address` | String | 合约地址 |
| `symbol` | String | 代币符号 |
| `price` | Float | 当前价格 |
| `price_change_percent` | Float | 24h 价格变化 |
| `price_change_percent1m/5m/1h` | Float | 1分钟/5分钟/1小时价格变化 |
| `swaps` | Integer | 交易次数 |
| `volume` | Float | 交易量 |
| `liquidity` | Float | 流动性 |
| `market_cap` | Float | 市值 |
| `smart_buy_24h` | Integer | 24h 聪明钱买入次数 |
| `smart_sell_24h` | Integer | 24h 聪明钱卖出次数 |
| `holder_count` | Integer | 持有者数量 |
| `buy_tax` | String | 买入税 |
| `sell_tax` | String | 卖出税 |
| `is_honeypot` | Integer | 是否蜜罐 (0=安全, 1=蜜罐) |
| `is_open_source` | Integer | 是否开源 |
| `renounced` | Integer | 是否放弃所有权 |
| `bluechip_owner_percentage` | Float | 蓝筹持有者比例 |
| `sniper_count` | Integer | 狙击者数量 |
| `smart_degen_count` | Integer | 聪明钱数量 |
| `lockInfo` | Object | 流动性锁定信息 |

---

## 附录 B：功能对比分析 (新增)

### B.1 现有功能 vs 开源仓库功能对比

| 功能  | gmgnai-wrapper | GMGN-API | Smart_Money_Follower | gmgn-TrendingAnalyzer |
|------|---------------|----------------|----------|---------------------|----------------------|
| 代币信息查询 | ✅ | ✅ | ✅ | ✅ | ✅ |
| 代币价格查询 | ✅ | ✅ | ❌ | ✅ | ✅ |
| 趋势代币排行 | ❌ | ✅ | ✅ | ❌ | ✅ |
| 多时间框架聚合 | ❌ | ❌ | ❌ | ❌ | ✅ |
| 钱包排行 | ✅ | ✅ | ❌ | ✅ | ❌ |
| 钱包详情 | ✅ | ✅ | ❌ | ✅ | ❌ |
| 钱包代币分布 | ❌ | ✅ | ❌ | ❌ | ❌ |
| Top 买家 | ✅ | ✅ | ❌ | ❌ | ❌ |
| Top 交易者 | ❌ | ✅ | ❌ | ❌ | ❌ |
| Top 持有者 | ❌ | ✅ | ❌ | ❌ | ❌ |
| 新交易对 | ❌ | ✅ | ❌ | ❌ | ❌ |
| Pump.Fun 进度 | ❌ | ❌ | ❌ | ❌ | ❌ |
| 狙击信号 | ❌ | ❌ | ❌ | ❌ | ❌ |
| 安全信息 | ✅ | ❌ | ❌ | ❌ | ❌ |
| Gas 费用 | ❌ | ✅ | ❌ | ❌ | ❌ |
| 多链支持 | ❌ (仅BSC) | ❌ (仅SOL) | ✅ | ❌ (仅SOL) | ❌ (仅SOL) |
| AI 分析 | ✅ | ❌ | ❌ | ❌ | ❌ |
| 可视化图表 | ✅ | ❌ | ❌ | ✅ | ✅ |
| 数据导出 | ✅ | ❌ | ❌ | ✅ | ✅ |

### B.2 v3.0 新增功能清单

基于开源仓库分析，v3.0 将新增以下功能：

1. **多链支持** - 支持 ETH、BSC、Base、SOL、Tron
2. **多时间框架趋势聚合** - 跨 1m/5m/1h/6h/24h 聚合分析
3. **新交易对监控** - 实时发现新上线代币
4. **Pump.Fun 代币进度** - 监控 bonding curve 进度
5. **狙击信号检测** - 识别被狙击的代币
6. **钱包代币分布** - 分析钱包 ROI 分布
7. **Top 交易者/持有者** - 代币交易者和持有者排行
8. **Gas 费用查询** - 实时 Gas 费用
9. **趋势可视化** - 散点图、气泡图等高级可视化

### B.3 技术实现建议

1. **Cloudflare 绕过**：使用 `tls-client` 库模拟浏览器 TLS 指纹
2. **请求随机化**：随机 User-Agent、随机 TLS 扩展顺序
3. **速率限制**：实现指数退避重试策略
4. **数据聚合**：使用 pandas 风格的数据处理逻辑
5. **缓存策略**：对趋势数据实现 60 秒缓存

---

## 附录 C：参考仓库 (新增)

| 仓库 | 作者 | 说明 | 许可证 |
|------|------|------|--------|
| [gmgnai-wrapper](https://github.com/1f1n/gmgnai-wrapper) | 1f1n | GMGN API 封装库 | - |
| [GMGN-API](https://github.com/imcrazysteven/GMGN-API) | imcrazysteven | GMGN API 文档 | MIT |
| [Smart_Money_Follower](https://github.com/yllvar/Smart_Money_Follower) | yllvar | 聪明钱跟踪工具 | MIT |
| [gmgn-TrendingAnalyzer](https://github.com/yllvar/gmgn-TrendingAnalyzer) | yllvar | 趋势分析器 | - |

---

## 附录 D：v4.0 新增信号类型 (新增)

### D.1 技术分析信号

| 信号类型 | 代码 | 说明 |
|----------|------|------|
| RSI 超卖买入 | `rsi_oversold_buy` | RSI < 30，超卖区域，潜在买入机会 |
| RSI 超买卖出 | `rsi_overbought_sell` | RSI > 70，超买区域，潜在卖出机会 |
| RSI + 成交量买入 | `rsi_volume_buy` | RSI < 30 + 成交量增加 + 阳线 |
| RSI + 成交量卖出 | `rsi_volume_sell` | RSI > 70 + 成交量减少 |

### D.2 庄家检测信号

| 信号类型 | 代码 | 说明 |
|----------|------|------|
| 庄家检测 | `market_maker_detected` | 检测到庄家行为模式 |
| 协调买入 | `coordinated_buying` | 多钱包协调买入 |
| 对倒洗盘 | `wash_trading` | 检测到洗盘行为 |
| 拉盘砸盘 | `pump_and_dump` | 检测到拉盘砸盘模式 |

### D.3 聪明钱发现信号

| 信号类型 | 代码 | 说明 |
|----------|------|------|
| 新聪明钱发现 | `new_smart_money_discovered` | 发现新的聪明钱候选地址 |
| 聪明钱验证 | `smart_money_verified` | 候选地址通过验证 |
| 聪明钱提升 | `smart_money_promoted` | 候选地址提升为正式聪明钱 |

---

## 附录 E：v4.0 架构变更 (新增)

### E.1 新增模块

```
crates/core/src/
├── algorithms/
│   ├── technical.rs           # RSI 技术指标计算
│   ├── market_maker.rs        # 庄家检测算法
│   └── smart_money_discovery.rs # 聪明钱发现算法
├── engines/
│   └── technical_signal.rs    # 技术信号引擎
└── services/
    └── dex/
        ├── mod.rs             # DEX 模块入口
        ├── types.rs           # 共享类型定义
        ├── okx_dex.rs         # OKX DEX 服务
        ├── oneinch.rs         # 1inch 服务
        └── aggregator.rs      # 报价聚合器
```

### E.2 新增 API 路由

```
crates/server/src/routes/
├── technical.rs               # 技术分析路由
├── market_maker.rs            # 庄家检测路由
├── smart_money.rs             # 聪明钱发现路由
└── dex.rs                     # DEX 聚合路由
```

### E.3 数据流

```
价格历史数据 → RSI 计算器 → 技术信号引擎 → 信号处理器 → WebSocket 推送
     ↓
交易数据 → 庄家检测器 → 庄家信号 → 信号处理器 → WebSocket 推送
     ↓
聪明钱交易 → 早期买入分析 → 候选发现 → 验证系统 → 聪明钱列表
     ↓
用户请求 → DEX 聚合器 → 多源报价 → 最优路径 → 返回报价
```
