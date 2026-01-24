# 链上神器 - 使用文档

## 目录

1. [快速开始](#快速开始)
2. [环境配置](#环境配置)
3. [运行项目](#运行项目)
4. [功能说明](#功能说明)
5. [API 接口](#api-接口)
6. [前端开发](#前端开发)
7. [常见问题](#常见问题)

---

## 快速开始

### 系统要求

- **Rust**: 1.75+ (推荐使用 rustup 安装)
- **Node.js**: 18+ (可选，用于前端工具)
- **Trunk**: 用于构建 WASM 前端

### 安装依赖

```bash
# 安装 Rust (如果未安装)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 添加 WASM 目标
rustup target add wasm32-unknown-unknown

# 安装 Trunk (前端构建工具)
cargo install trunk

# 安装 wasm-bindgen-cli (可选)
cargo install wasm-bindgen-cli
```

### 克隆并构建

```bash
# 进入项目目录
cd E:\vibecoding\onchain-tool

# 构建所有模块
cargo build --release

# 构建前端
cd crates/frontend
trunk build --release
```

---

## 环境配置

### 配置文件

在项目根目录创建 `.env` 文件：

```env
# 服务器配置
SERVER_HOST=127.0.0.1
SERVER_PORT=3000

# 数据库
DATABASE_URL=sqlite:data/addresses.db

# GMGN API (区块链数据)
GMGN_API_BASE_URL=https://api.gmgn.ai
GMGN_API_KEY=your_api_key_here

# Grok API (AI 分析)
GROK_API_BASE_URL=https://api.x.ai
GROK_API_KEY=your_grok_api_key_here

# WebSocket 节点
BSC_WS_URL=wss://bsc-ws-node.nariox.org:443
ETH_WS_URL=wss://mainnet.infura.io/ws/v3/YOUR_PROJECT_ID
SOLANA_WS_URL=wss://api.mainnet-beta.solana.com

# 扫描器阈值
MIN_LARGE_TX_USD=10000
MIN_SMART_MONEY_TX_USD=50000
MAX_RISK_SCORE=80

# 缓存设置 (秒)
CACHE_TTL_TOKEN=300
CACHE_TTL_ADDRESS=600
CACHE_TTL_TRENDING=60
```

### 数据库初始化

数据库会在首次运行时自动创建。默认位置：`data/addresses.db`

---

## 运行项目

### 启动后端服务器

```bash
# 开发模式 (带日志)
RUST_LOG=debug cargo run -p server

# 生产模式
cargo run -p server --release
```

服务器默认运行在 `http://127.0.0.1:3000`

### 启动前端开发服务器

```bash
cd crates/frontend

# 开发模式 (热重载)
trunk serve

# 生产构建
trunk build --release
```

前端开发服务器默认运行在 `http://127.0.0.1:8080`

### 导入 CSV 数据

```bash
cargo run -p server --bin import_csv -- path/to/addresses.csv
```

CSV 格式要求：
```csv
address,chain,label,grade
0x123...,ethereum,Whale Wallet,A
```

---

## 功能说明

### 1. 仪表盘 (Dashboard)

首页概览，显示：
- 追踪地址数量
- 聪明钱地址数量
- 未读信号数量
- 当前选择的链
- 最新交易信号
- 热门代币列表

### 2. 聪明钱追踪 (Addresses)

管理和分析钱包地址：
- 查看地址列表和评分
- 按链筛选地址
- 查看地址详情和交易历史
- 添加/删除追踪地址

**地址评级说明：**
| 等级 | 描述 |
|------|------|
| S | 顶级聪明钱，胜率 > 80% |
| A | 优质地址，胜率 > 70% |
| B | 良好地址，胜率 > 60% |
| C | 普通地址，胜率 > 50% |
| D | 低质量地址，胜率 < 50% |

### 3. 代币分析 (Tokens)

代币风险评估和分析：
- 代币基本信息
- 风险评分 (0-100)
- 持仓分布分析
- 流动性检测
- 合约安全检查

**风险等级：**
| 等级 | 分数范围 | 描述 |
|------|----------|------|
| 安全 | 0-20 | 低风险，可放心交易 |
| 低风险 | 21-40 | 较安全，注意仓位 |
| 中风险 | 41-60 | 需谨慎，建议小仓位 |
| 高风险 | 61-80 | 高风险，不建议参与 |
| 极高风险 | 81-100 | 极度危险，可能是骗局 |

### 4. 趋势分析 (Trending)

多时间维度的热门代币：
- 5 分钟热门
- 1 小时热门
- 6 小时热门
- 24 小时热门

### 5. 新币发现 (Discovery)

实时发现新上线的代币：
- 新交易对监控
- 早期流动性检测
- 创建者地址分析
- 风险预警

### 6. AI 信号 (Signals)

AI 驱动的交易信号：
- 实时信号推送 (WebSocket)
- 信号类型：买入/卖出/警告
- 信号强度评估
- AI 分析解读

---

## API 接口

### 基础 URL

```
http://127.0.0.1:3000/api
```

### 地址相关

```http
# 获取地址列表
GET /api/addresses?chain=ethereum&limit=50

# 获取顶级地址
GET /api/addresses/top?chain=solana&limit=100

# 获取地址详情
GET /api/addresses/{address}

# 添加地址
POST /api/addresses
Content-Type: application/json
{
  "address": "0x...",
  "chain": "ethereum",
  "label": "My Wallet"
}

# 删除地址
DELETE /api/addresses/{address}
```

### 代币相关

```http
# 获取代币列表
GET /api/tokens?chain=bsc&limit=20

# 获取代币详情
GET /api/tokens/{address}?chain=ethereum

# 分析代币风险
POST /api/tokens/analyze
Content-Type: application/json
{
  "address": "0x...",
  "chain": "ethereum"
}
```

### 趋势相关

```http
# 获取热门代币
GET /api/trending/tokens?timeframe=1h&chain=solana&limit=10

# 获取趋势统计
GET /api/trending/stats
```

### 新币发现

```http
# 获取新交易对
GET /api/discovery/new-pairs?chain=bsc&limit=20

# 获取最新代币
GET /api/discovery/latest?hours=24
```

### AI 信号

```http
# 获取信号列表
GET /api/ai/signals?chain=ethereum&limit=50

# 获取未读信号数量
GET /api/ai/signals/unread

# AI 分析
POST /api/ai/analyze
Content-Type: application/json
{
  "token_address": "0x...",
  "chain": "ethereum"
}
```

### WebSocket

```javascript
// 连接实时信号
const ws = new WebSocket('ws://127.0.0.1:3000/ws/signals');

ws.onmessage = (event) => {
  const signal = JSON.parse(event.data);
  console.log('New signal:', signal);
};

// 信号格式
{
  "type": "signal",
  "data": {
    "id": "uuid",
    "signal_type": "buy",
    "token_address": "0x...",
    "chain": "ethereum",
    "strength": 85,
    "message": "Large whale accumulation detected",
    "timestamp": "2024-01-01T00:00:00Z"
  }
}
```

---

## 前端开发

### 项目结构

```
crates/frontend/
├── index.html          # HTML 入口 + 全局样式
├── Cargo.toml          # Rust 依赖
├── Trunk.toml          # Trunk 配置
└── src/
    ├── lib.rs          # WASM 入口
    ├── app.rs          # 主应用 + 路由
    ├── api/            # API 客户端
    ├── components/     # UI 组件
    │   ├── badges/     # 徽章组件
    │   ├── cards/      # 卡片组件
    │   ├── common/     # 通用组件
    │   ├── domain/     # 业务组件
    │   └── layout/     # 布局组件
    ├── hooks/          # 自定义 Hooks
    ├── pages/          # 页面组件
    ├── state/          # 全局状态
    └── utils/          # 工具函数
```

### 设计系统

项目使用 **Material Design 3** 设计系统：

#### 颜色变量

```css
/* 主色 */
--md-primary: #80CBC4;
--md-on-primary: #003731;

/* 次色 */
--md-secondary: #B0BEC5;
--md-on-secondary: #1C2B30;

/* 表面色 */
--md-surface: #121212;
--md-surface-container: #1E1E1E;

/* 语义色 */
--md-success: #81C784;
--md-error: #F2B8B5;
--md-warning: #FFD54F;
```

#### 组件使用

```rust
use crate::components::common::{Button, ButtonVariant};
use crate::components::cards::{GlassCard, CardVariant};

// 按钮
view! {
    <Button variant=ButtonVariant::Filled on_click=handle_click>
        "点击我"
    </Button>
}

// 卡片
view! {
    <GlassCard variant=CardVariant::Elevated>
        <p>"卡片内容"</p>
    </GlassCard>
}
```

#### Material Symbols 图标

```rust
// 使用 Material Symbols
view! {
    <span class="material-symbols-outlined">"dashboard"</span>
    <span class="material-symbols-outlined filled">"favorite"</span>
}
```

常用图标：
- `dashboard` - 仪表盘
- `account_balance_wallet` - 钱包
- `token` - 代币
- `trending_up` - 上涨
- `trending_down` - 下跌
- `sensors` - 信号
- `search` - 搜索
- `settings` - 设置

---

## 常见问题

### Q: 编译失败，提示找不到 wasm32 目标

```bash
rustup target add wasm32-unknown-unknown
```

### Q: Trunk 构建失败

确保安装了正确版本：
```bash
cargo install trunk --version 0.18.0
```

### Q: WebSocket 连接失败

1. 确保后端服务器正在运行
2. 检查防火墙设置
3. 确认 WebSocket URL 正确

### Q: 数据库错误

```bash
# 删除旧数据库重新创建
rm -rf data/addresses.db
cargo run -p server
```

### Q: API 请求返回 CORS 错误

后端已配置 CORS，如果仍有问题：
1. 确保前端和后端在同一域名下
2. 或配置代理

### Q: 中文路径编译失败 (Windows)

将项目移动到纯英文路径：
```bash
# 推荐路径
E:\projects\onchain-tool
C:\dev\onchain-tool
```

---

## 支持的链

| 链 | 标识 | WebSocket |
|----|------|-----------|
| Ethereum | `ethereum` | 需要 Infura/Alchemy |
| BSC | `bsc` | 公共节点可用 |
| Solana | `solana` | 公共节点可用 |
| Base | `base` | 需要配置 |
| Tron | `tron` | 需要配置 |

---

## 更新日志

### v0.1.0 (2024-01)
- 初始版本
- Material Design 3 前端样式
- 多链支持 (ETH, BSC, Solana, Base, Tron)
- 聪明钱追踪
- 代币风险分析
- AI 信号系统
- 实时 WebSocket 推送

---

## 联系方式

如有问题或建议，请提交 Issue 或 PR。
