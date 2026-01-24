# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

链上神器 (On-Chain Artifact) is a multi-chain blockchain analysis platform built in Rust. It tracks "smart money" wallets, detects trading signals in real-time, analyzes token risk, and provides AI-powered analysis via Grok API.

## Build & Run Commands

```bash
# Build (debug)
cargo build

# Build (release)
cargo build --release

# Run server
cargo run -p server --release

# Run with debug logging
RUST_LOG=debug cargo run -p server

# Import CSV data
cargo run -p server --bin import_csv -- <filename.csv>

# Run tests
cargo test

# Build frontend (requires trunk)
cd crates/frontend && trunk build --release
```

## Architecture

### Workspace Structure

```
crates/
├── common/    # Shared types (Chain, Signal, Token, WalletAddress)
├── db/        # SQLite layer with sqlx, repository pattern
├── core/      # Business logic (algorithms, engines, scanners, services)
├── server/    # Actix-web API server (port 3000)
└── frontend/  # Leptos WASM frontend (in development)
```

### Core Module Organization

- **algorithms/** - Scoring and risk assessment (`address_scoring.rs`, `token_risk.rs`, `trending.rs`)
- **engines/** - Business logic orchestration (`address_screener`, `token_analyzer`, `ai_signal`, `monitor`, `discovery`, `trending`, `signal_processor`)
- **scanner/** - Blockchain WebSocket scanners (`bsc_scanner`, `eth_scanner`, `solana_scanner`, `chain_scanner`, `transaction_parser`, `smart_money_tracker`)
- **services/** - External API wrappers (`gmgn.rs` for blockchain data, `grok.rs` for AI, `cache.rs`)

### Data Flow

```
External APIs (GMGN, Grok, RPC Nodes)
    ↓
Services Layer (GmgnService, GrokService)
    ↓
Core Engines (Analyzers, Scanners, Processors)
    ↓
Database Layer (SQLite via sqlx)
    ↓
API Routes (Actix-web) + WebSocket (/ws/signals)
```

### Key Patterns

- **Async-first**: All I/O uses Tokio async runtime
- **Arc-based sharing**: Thread-safe shared state across handlers
- **Repository pattern**: Database abstraction in `crates/db`
- **Engine pattern**: Complex business logic encapsulated in engine structs

## Configuration

Environment variables in `.env`:

- `SERVER_HOST`, `SERVER_PORT` - Server binding (default: 127.0.0.1:3000)
- `DATABASE_URL` - SQLite connection string
- `GMGN_API_BASE_URL`, `GMGN_API_KEY` - Blockchain data API
- `GROK_API_BASE_URL`, `GROK_API_KEY` - AI analysis API
- `BSC_WS_URL`, `ETH_WS_URL`, `SOLANA_WS_URL` - Chain WebSocket endpoints
- `MIN_LARGE_TX_USD`, `MIN_SMART_MONEY_TX_USD`, `MAX_RISK_SCORE` - Scanner thresholds
- `CACHE_TTL_*` - Cache expiration settings

## API Endpoints

- `/api/addresses` - Wallet address management and scoring
- `/api/tokens` - Token analysis and risk assessment
- `/api/ai/signals`, `/api/ai/analyze` - AI-powered analysis
- `/api/trending/tokens` - Multi-timeframe trending analysis
- `/api/discovery/new-pairs` - New token discovery
- `WS /ws/signals` - Real-time signal streaming

## Database

SQLite database at `data/addresses.db` with tables:
- `addresses` - Wallet data with scoring and PnL metrics
- `tokens` - Token info with risk scores
- `signals` - Trading signals
- `ai_signals` - AI-generated analysis
- `trending_tokens` - Trending aggregation
- `new_tokens` - Discovered tokens

## Supported Chains

BSC, Ethereum, Solana, Base, Tron (defined in `crates/common/src/types/chain.rs`)

---

## Checkpoint 记录

### 2026-01-24 - 初始检查点

**项目**: 链上神器 v0.1.0
**分支**: master
**里程碑**: 项目初始化完成

#### 技术状态
- 代码质量: 良好 - Rust workspace 结构清晰，模块划分合理
- 架构健康: 8/10 - 分层架构完整，async-first 设计

#### 文档维护
- [x] CLAUDE.md: 已创建，包含完整架构说明
- [x] README.md: 完整，包含功能说明和 API 文档
- [x] PRD.md: 详细产品需求文档

#### 当前进度
- Phase 1-6: 已完成（核心算法、后端、前端基础、实时监控、AI信号）
- Phase 7-9: 进行中（多链架构、新币发现、优化）

#### Git 提交
- `43495f5` - Initial commit
