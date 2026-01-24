# 链上神器 - 产品需求文档 (PRD) v3.0

> **更新日期**: 2026-01-22
> **版本**: v3.0 (基于 GMGN 开源生态分析增强)

## 一、产品概述

### 1.1 产品名称
**链上神器** - 多链 Memecoin AI 智能分析平台

### 1.2 产品定位
一站式 Memecoin 链上分析工具，集成 AI 智能分析、聪明钱追踪、代币风险评估、实时信号监控、趋势分析等功能。**支持多链**（Solana、BSC、ETH、Base、Tron）。

### 1.3 核心价值
- **AI 智能分析**：基于 Grok AI 生成专业的代币分析报告
- **链上数据分析**：老鼠仓检测、同源钱包分析、Dev 行为追踪
- **聪明钱筛选**：多维度权重算法筛选优质地址
- **实时信号监控**：监控聪明钱交易，第一时间获取买入信号
- **风险评估系统**：综合评分体系，量化代币风险
- **多时间框架趋势分析**：跨时间周期聚合分析，识别持续热门代币 (新增)
- **多链支持**：支持 Solana、ETH、BSC、Base、Tron 等主流链 (新增)
- **狙击信号检测**：识别被狙击的新代币 (新增)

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

---

## 三、技术架构

### 3.1 技术栈
| 层级 | 技术 | 说明 |
|------|------|------|
| 前端 | HTML + TailwindCSS + Chart.js | 轻量级，易部署 |
| 后端 | Node.js + Express | 与现有代码兼容 |
| 数据库 | SQLite (better-sqlite3) | 轻量级本地存储 |
| AI | Grok API | 智能分析报告生成 |
| 缓存 | 内存缓存 | 减少 API 调用 |
| 定时任务 | node-cron | 定时扫描 |
| 实时通信 | WebSocket | 信号推送 |
| HTTP 客户端 | tls-client (Python) / axios (Node.js) | 绕过 Cloudflare 保护 |
| 数据分析 | pandas + matplotlib (可选) | 趋势分析可视化 |

### 3.2 数据源
- **GMGN API**：钱包数据、交易数据、代币信息、趋势数据
- **Grok API**：AI 分析报告生成
- **现有 CSV**：地址标签库

### 3.3 文件结构
```
链上神器/
├── package.json
├── config.js                    # 配置文件
├── server.js                    # 主服务入口
│
├── src/
│   ├── algorithms/
│   │   ├── AddressScoringAlgorithm.js   # 地址评分算法
│   │   ├── TokenRiskAlgorithm.js        # 代币风险算法
│   │   └── TrendingAggregator.js        # 趋势聚合算法 (新增)
│   │
│   ├── modules/
│   │   ├── AddressScreener.js           # 地址筛选器
│   │   ├── TokenAnalyzer.js             # 代币分析器
│   │   ├── MonitorEngine.js             # 监控引擎
│   │   ├── AISignalEngine.js            # AI 信号引擎
│   │   ├── TrendingAnalyzer.js          # 趋势分析器 (新增)
│   │   └── NewTokenDiscovery.js         # 新代币发现 (新增)
│   │
│   ├── services/
│   │   ├── GmgnService.js               # GMGN API 封装 (增强)
│   │   ├── GrokService.js               # Grok AI API 封装
│   │   ├── OnChainAnalyzer.js           # 链上数据分析
│   │   └── DatabaseService.js           # 数据库服务
│   │
│   └── api/
│       └── routes.js                    # API 路由
│
├── public/
│   ├── index.html                       # 主页面
│   ├── trending.html                    # 趋势分析页面 (新增)
│   ├── new-tokens.html                  # 新代币页面 (新增)
│   ├── css/
│   │   └── style.css
│   └── js/
│       ├── app.js                       # 前端主逻辑
│       ├── charts.js                    # 图表组件
│       ├── trending.js                  # 趋势分析逻辑 (新增)
│       └── websocket.js                 # WebSocket 客户端
│
├── data/
│   ├── addresses.db                     # SQLite 数据库
│   └── cache/                           # 缓存目录
│
└── scripts/
    ├── import-csv.js                    # 导入现有 CSV
    └── batch-scan.js                    # 批量扫描脚本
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

| 功能 | 链上神器 v2.0 | gmgnai-wrapper | GMGN-API | Smart_Money_Follower | gmgn-TrendingAnalyzer |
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
