# 链上神器

智能链上分析工具 - 实时追踪聪明钱，发现投资机会

## 功能特性

### 🔍 实时链上扫描
- **多链支持**: BSC (主要)、Ethereum、Solana
- **WebSocket 实时监控**: 通过 RPC 节点实时扫描链上交易
- **聪明钱追踪**: 监控高质量地址的所有交易
- **新代币发现**: 第一时间发现新上线的交易对

### 📊 智能信号系统
- **聪明钱买入/卖出信号**: 当高评分地址交易时触发
- **大额交易信号**: 监控超过阈值的大额交易
- **多聪明钱共识信号**: 多个聪明钱同时买入同一代币 (最强信号)
- **新币早期买入信号**: 聪明钱在代币上线早期买入
- **异常资金流动信号**: 检测异常的资金流入/流出

### 🎯 风险评估
- **代币风险评分**: 基于流动性、持仓集中度、合约风险等
- **地址评分系统**: 基于胜率、盈亏、交易频率等
- **自动过滤高风险代币**: 风险评分超过阈值不生成信号

### 🤖 AI 分析 (可选)
- **Grok AI 集成**: 对代币进行深度分析
- **智能信号解读**: AI 解释信号的意义和潜在影响

## 快速开始

### 1. 配置环境变量

复制 `.env` 文件并填写配置:

```bash
# BSC RPC (必需 - 用于扫描)
BSC_WS_URL=wss://your-bsc-ws-endpoint
BSC_HTTP_URL=https://bsc-dataseed.binance.org

# 可选: Ethereum, Solana
ETH_WS_URL=wss://your-eth-ws-endpoint
SOLANA_WS_URL=wss://your-solana-ws-endpoint

# 可选: AI 分析
GROK_API_KEY=your-grok-api-key
```

### 2. 推荐的 RPC 服务商

| 服务商 | BSC | ETH | Solana | 免费额度 |
|--------|-----|-----|--------|----------|
| QuickNode | ✅ | ✅ | ✅ | 有限 |
| Ankr | ✅ | ✅ | ✅ | 有 |
| NodeReal | ✅ | ❌ | ❌ | 有 |
| Alchemy | ❌ | ✅ | ✅ | 有 |
| Helius | ❌ | ❌ | ✅ | 有 |

### 3. 编译运行

```bash
# 编译
cargo build --release

# 运行
cargo run -p server --release
```

### 4. 访问

- Web 界面: http://localhost:3000
- API 文档: http://localhost:3000/api
- WebSocket: ws://localhost:3000/ws/signals

## API 端点

### 地址相关
- `GET /api/addresses` - 获取地址列表
- `GET /api/addresses/top` - 获取顶级地址
- `GET /api/addresses/{addr}` - 获取地址详情
- `POST /api/addresses/import` - 导入地址

### 代币相关
- `GET /api/tokens` - 获取代币列表
- `GET /api/tokens/{addr}` - 获取代币详情
- `GET /api/tokens/{addr}/risk` - 快速风险检查
- `GET /api/tokens/{addr}/analyze` - 分析代币

### 信号相关
- `GET /api/ai/signals` - 获取信号列表
- `POST /api/ai/analyze` - AI 分析代币
- `WS /ws/signals` - WebSocket 实时信号

### 趋势相关
- `GET /api/trending/tokens` - 获取趋势代币
- `GET /api/trending/smart-money` - 聪明钱流入代币
- `GET /api/trending/buy-pressure` - 高买入压力代币

### 新代币发现
- `GET /api/discovery/new-pairs` - 获取新交易对
- `GET /api/discovery/smart-money-picks` - 聪明钱关注的新币
- `GET /api/discovery/safe` - 低风险新币

## 信号类型说明

| 信号类型 | 说明 | 强度 |
|----------|------|------|
| SmartMoneyBuy | 聪明钱买入 | 中-高 |
| SmartMoneySell | 聪明钱卖出 | 中 |
| LargeTransaction | 大额交易 | 中 |
| NewTokenEarlyBuy | 新币早期买入 | 高 |
| MultipleSmartMoneyBuy | 多聪明钱同时买入 | 非常高 |
| AbnormalFlow | 异常资金流动 | 中 |
| WhaleActivity | 鲸鱼活动 | 高 |

## 项目结构

```
链上神器/
├── crates/
│   ├── common/          # 共享类型
│   ├── db/              # 数据库层
│   ├── core/            # 核心逻辑
│   │   ├── algorithms/  # 评分算法
│   │   ├── engines/     # 业务引擎
│   │   ├── scanner/     # 链上扫描器
│   │   └── services/    # 外部服务
│   ├── server/          # API 服务器
│   └── frontend/        # Leptos 前端 (开发中)
├── static/              # 静态文件
├── data/                # 数据库文件
└── .env                 # 配置文件
```

## 技术栈

- **后端**: Rust + Actix-web
- **数据库**: SQLite (sqlx)
- **链上扫描**: tokio-tungstenite (WebSocket)
- **前端**: Leptos (开发中) / 临时 HTML

## License

MIT
