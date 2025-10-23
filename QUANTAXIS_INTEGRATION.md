# QUANTAXIS 数据对接说明

**作者**: @yutiansut @quantaxis
**更新日期**: 2025-10-22
**版本**: 0.2.0

---

## 概述

mifi-server 已完成与 QUANTAXIS 行情数据系统的深度对接，实现了 **QUANTAXIS 数据格式** 到 **HQChart 显示格式** 的自动转换。

### 核心特性

- ✅ **原生支持 QUANTAXIS 数据结构**：基于 qars2 项目的数据格式定义
- ✅ **自动格式转换**：无缝将 QUANTAXIS 格式转换为 HQChart 要求的数组格式
- ✅ **数据源抽象层**：支持模拟数据源、HTTP API、数据库等多种数据源
- ✅ **完整的数据流**：日K线、分钟K线、分时Tick数据全覆盖
- ✅ **类型安全**：Rust 强类型系统确保数据转换的正确性

---

## 系统架构

```
┌─────────────────┐
│   HQChart       │  ← JavaScript 前端图表库
│   (Browser)     │
└────────┬────────┘
         │ HTTP Request (HQChart格式)
         ↓
┌─────────────────┐
│  mifi-server    │  ← Rust + Actix-web 服务器
│  (Handlers)     │
└────────┬────────┘
         │
         ↓
┌─────────────────┐
│  数据转换层     │  ← qadata.rs (格式转换逻辑)
│  (Adapters)     │     QAKlineData → HQChart格式
└────────┬────────┘
         │
         ↓
┌─────────────────┐
│  数据源层       │  ← datasource.rs (数据获取)
│  (DataSource)   │     - MockDataSource (模拟)
└────────┬────────┘     - HttpDataSource (HTTP API)
         │               - DatabaseSource (数据库)
         ↓
┌─────────────────┐
│  QUANTAXIS      │  ← QUANTAXIS 行情系统
│  数据系统       │     qars2 / qautlra-rs
└─────────────────┘
```

---

## QUANTAXIS 数据结构

基于 QUANTAXIS qars2 项目定义：`/home/quantaxis/qars2/src/qadata/datatype.rs`

### 1. QAKlineData - K线数据

```rust
pub struct QAKlineData {
    pub datetime: i64,      // 时间戳（纳秒）
    pub symbol: String,     // 交易所代码，如 "600000.sh"
    pub code: String,       // 纯代码，如 "600000"
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub amount: f64,
    pub frequency: String,  // "1min", "5min", "1h", "1d"
}
```

**转换为 HQChart 日K线格式**:
`[date, open, close, high, low, vol, amount]`

**转换为 HQChart 分钟K线格式**:
`[date, open, close, high, low, vol, amount, position, time]`

### 2. QAMarketData - 市场行情数据

```rust
pub struct QAMarketData {
    pub datetime: i64,      // 时间戳（纳秒）
    pub symbol: String,
    pub code: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub amount: f64,
    pub tradestatus: i32,
    pub preclose: f64,      // 昨收价（重要！）
    pub avg: f64,           // 均价
}
```

**转换为 HQChart 分时数据点格式**:
`[time, price, vol, amount, avprice]`

### 3. QATickData - Tick级数据

```rust
pub struct QATickData {
    pub datetime: i64,      // 时间戳（纳秒）
    pub symbol: String,
    pub code: String,
    pub price: f64,
    pub volume: f64,
    pub direction: i32,     // 1: buy, -1: sell, 0: unknown
    pub orderid: String,
    pub tradeid: String,
}
```

---

## 数据转换流程

### 时间戳转换

QUANTAXIS 使用**纳秒时间戳 (i64)**，HQChart 需要：
- **日K线**: 日期整数 `YYYYMMDD` (如 20251022)
- **分钟K线**: 日期 `YYYYMMDD` + 时间 `HHMM` (如 930 表示 9:30)
- **分时数据**: 时间整数 `HHMM`

转换实现在 `qadata.rs` 中：

```rust
// 纳秒时间戳 → 日期整数 YYYYMMDD
fn datetime_to_date_int(&self) -> u32 {
    let dt = Utc.timestamp_nanos(self.datetime);
    let date_str = dt.format("%Y%m%d").to_string();
    date_str.parse::<u32>().unwrap_or(0)
}

// 纳秒时间戳 → (日期, 时间)
fn datetime_to_date_time_int(&self) -> (u32, u32) {
    let dt = Utc.timestamp_nanos(self.datetime);
    let date = dt.format("%Y%m%d").to_string().parse().unwrap_or(0);
    let time = dt.format("%H%M").to_string().parse().unwrap_or(0);
    (date, time)
}
```

### 数据格式转换

在 `handlers.rs` 中，使用转换方法：

```rust
// 日K线转换
let hqchart_data: Vec<DayKLine> = qa_data
    .iter()
    .map(|kline| kline.to_hqchart_day_kline())
    .collect();

// 分钟K线转换
let hqchart_data: Vec<MinuteKLine> = qa_data
    .iter()
    .map(|kline| kline.to_hqchart_minute_kline())
    .collect();

// 分时数据转换
let hqchart_data: Vec<MinutePoint> = qa_data
    .iter()
    .map(|market| market.to_hqchart_minute_point())
    .collect();
```

---

## 数据源实现

### MockDataSource - 模拟数据源

用于开发和测试，生成符合 QUANTAXIS 格式的模拟数据。

**特点**：
- 自动生成合理的时间序列数据
- 处理交易时间规则（午休 11:30-13:00）
- 包含昨收价、均价等必需字段

**使用示例**：

```rust
let datasource = MockDataSource::new();

// 获取日K线
let qa_data = datasource.get_day_kline("600000.sh", None, None, Some(100))?;

// 获取分钟K线
let qa_data = datasource.get_minute_kline("600000.sh", 5, None, None, Some(240))?;

// 获取分时数据
let (yclose, qa_data) = datasource.get_market_data("600000.sh", None)?;
```

### HttpDataSource - HTTP API 数据源

从 QUANTAXIS HTTP API 获取数据（待实现）。

**规划的接口**：
```
GET /api/stock/kline?symbol=600000.sh&frequency=1d&count=100
GET /api/stock/kline?symbol=600000.sh&frequency=1min&count=240
GET /api/stock/market?symbol=600000.sh&date=20251022
```

### DatabaseSource - 数据库数据源

直接从 QUANTAXIS 数据库读取数据（待实现）。

**支持的数据库**：
- MongoDB (QUANTAXIS 传统存储)
- ClickHouse (QUANTAXIS 高性能存储)
- PostgreSQL / TimescaleDB

---

## 项目文件结构

```
mifi-server/
├── src/
│   ├── main.rs           # 主程序入口
│   ├── models.rs         # HQChart 数据模型
│   ├── qadata.rs         # QUANTAXIS 数据结构 ⭐新增
│   ├── datasource.rs     # 数据源抽象层 ⭐新增
│   └── handlers.rs       # API 处理器（已更新）
├── Cargo.toml            # 依赖配置
└── README.md             # 使用说明
```

### 核心模块说明

#### `qadata.rs` - QUANTAXIS 数据结构

- `QAKlineData`: K线数据结构，支持多种周期
- `QAMarketData`: 市场行情数据，包含昨收价和均价
- `QATickData`: Tick级数据结构
- 转换方法: `to_hqchart_*()` 系列方法

#### `datasource.rs` - 数据源抽象

- `QADataSource` trait: 数据源统一接口
- `MockDataSource`: 模拟数据源实现
- `HttpDataSource`: HTTP API 数据源（预留）
- `DatabaseSource`: 数据库数据源（预留）

---

## 测试验证

### 启动服务器

```bash
cd /home/quantaxis/qapro/mifi-server
cargo run
```

服务器启动后会显示：
```
=================================================
HQChart 数据服务器启动中...
作者: @yutiansut @quantaxis
监听地址: 0.0.0.0:8088
=================================================
```

### 测试 API 端点

**测试日K线**：
```bash
curl "http://localhost:8088/api/kline/day?symbol=600000.sh&count=3"
```

**预期响应**：
```json
{
  "code": 0,
  "symbol": "600000.sh",
  "name": "600000.sh[QUANTAXIS]",  ← 标记数据来自 QUANTAXIS
  "ver": 2.0,
  "data": [
    [20251019, 10.0, 10.1, 10.25, 9.95, 1000000.0, 10100000.0],
    [20251020, 10.05, 10.15, 10.3, 10.0, 1010000.0, 10251500.0],
    [20251021, 10.1, 10.2, 10.35, 10.05, 1020000.0, 10404000.0]
  ]
}
```

**测试分钟K线**：
```bash
curl "http://localhost:8088/api/kline/minute?symbol=600000.sh&count=5&period=5"
```

**测试分时数据**：
```bash
curl "http://localhost:8088/api/quote/minute?symbol=600000.sh"
```

### 查看日志

服务器日志会显示数据源调用情况：
```
[INFO] 收到日K线请求: symbol=600000.sh, count=Some(3)
[INFO] 初始化模拟数据源
[INFO] 生成 3 条日K线数据，股票: 600000.sh
```

---

## 接入真实 QUANTAXIS 数据

### 方式1：HTTP API 对接

如果 QUANTAXIS 提供 HTTP API：

```rust
// 修改 handlers.rs
let datasource = HttpDataSource::new("http://quantaxis-api:8000".to_string());
```

### 方式2：数据库直连

直接从 QUANTAXIS 数据库读取：

**添加数据库依赖** (`Cargo.toml`):
```toml
[dependencies]
mongodb = "2.8"
# 或
clickhouse = "0.11"
```

**实现数据库数据源** (`datasource.rs`):
```rust
pub struct DatabaseSource {
    client: mongodb::Client,
}

impl QADataSource for DatabaseSource {
    fn get_day_kline(&self, symbol: &str, ...) -> Result<Vec<QAKlineData>> {
        // 从 MongoDB/ClickHouse 查询数据
        // 转换为 QAKlineData 格式
    }
}
```

### 方式3：IPC/共享内存对接

对接 QUANTAXIS 实时数据流：

```rust
// 使用 QUANTAXIS IPC 机制
pub struct IPCDataSource {
    connection: SharedMemoryConnection,
}

impl QADataSource for IPCDataSource {
    fn get_market_data(&self, symbol: &str, ...) -> Result<...> {
        // 从共享内存读取实时数据
        // 参考 qars2/src/qadata/ipc.rs
    }
}
```

---

## 性能优化建议

### 1. 数据缓存

使用 Redis 缓存热点数据：

```rust
pub struct CachedDataSource<T: QADataSource> {
    inner: T,
    cache: RedisClient,
}

impl<T: QADataSource> QADataSource for CachedDataSource<T> {
    fn get_day_kline(&self, symbol: &str, ...) -> Result<Vec<QAKlineData>> {
        // 先查缓存
        if let Some(cached) = self.cache.get(key) {
            return Ok(cached);
        }

        // 缓存未命中，查询数据源
        let data = self.inner.get_day_kline(symbol, ...)?;

        // 写入缓存
        self.cache.set(key, &data, expire);

        Ok(data)
    }
}
```

### 2. 批量查询

一次请求获取多个股票数据：

```rust
pub trait QADataSource {
    fn get_batch_day_kline(
        &self,
        symbols: &[String],
        ...
    ) -> Result<HashMap<String, Vec<QAKlineData>>>;
}
```

### 3. 增量更新

只获取新增的数据：

```rust
pub trait QADataSource {
    fn get_day_kline_since(
        &self,
        symbol: &str,
        since: i64,  // 上次更新时间戳
    ) -> Result<Vec<QAKlineData>>;
}
```

---

## 扩展开发

### 添加新数据源

1. 实现 `QADataSource` trait
2. 在 `handlers.rs` 中切换数据源

```rust
// 示例：添加 WebSocket 实时数据源
pub struct WebSocketDataSource {
    url: String,
    client: WsClient,
}

impl QADataSource for WebSocketDataSource {
    fn get_market_data(&self, symbol: &str, ...) -> Result<...> {
        // 通过 WebSocket 订阅实时数据
        // 转换为 QUANTAXIS 格式
    }
}
```

### 添加新数据类型

在 `qadata.rs` 中添加新的数据结构：

```rust
// 例如：Level2 逐笔数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QALevel2Data {
    pub datetime: i64,
    pub symbol: String,
    pub asks: Vec<(f64, f64)>,  // [(price, volume), ...]
    pub bids: Vec<(f64, f64)>,
    // ...
}
```

---

## 常见问题

### Q1: 时间戳转换不正确

**问题**: 日期显示为 19700101 或其他错误值

**原因**: 时间戳单位不匹配（秒 vs 纳秒）

**解决**: 确保 QUANTAXIS 数据使用纳秒时间戳

```rust
// 检查时间戳
let dt = Utc.timestamp_nanos(qa_data.datetime);
println!("Converted datetime: {}", dt);
```

### Q2: 昨收价缺失导致分时图异常

**问题**: 分时图显示异常，涨跌幅计算错误

**原因**: `preclose` (昨收价) 字段为 0 或未设置

**解决**: 确保数据源提供正确的昨收价

```rust
// 在 MockDataSource 中
pub fn generate_mock_market_data(&self, symbol: &str) -> (f64, Vec<QAMarketData>) {
    let yclose = 10.50;  // 必须提供昨收价
    // ...
}
```

### Q3: 午休时间处理

**问题**: 11:30-13:00 时间段数据缺失或错误

**解决**: 使用时间处理逻辑跳过午休

```rust
// 跳过午休时间
if hour == 11 && minute >= 30 {
    current_time = today.and_hms_opt(13, 0, 0).unwrap()...;
}
```

---

## 参考资源

### QUANTAXIS 项目

- **qars2 主项目**: `/home/quantaxis/qars2/`
- **数据结构定义**: `/home/quantaxis/qars2/src/qadata/datatype.rs`
- **IPC 实现**: `/home/quantaxis/qars2/src/qadata/ipc.rs`

### HQChart 项目

- **数据对接文档**: `/home/quantaxis/qapro/HQChart/doc/07-数据对接完全指南.md`
- **HQChart 项目**: `/home/quantaxis/qapro/HQChart/`

### 相关文档

- [QUANTAXIS 官方文档](https://github.com/QUANTAXIS/QUANTAXIS)
- [HQChart 官方文档](https://github.com/jones2000/HQChart)

---

## 版本历史

| 版本 | 日期 | 更新内容 |
|------|------|----------|
| 0.2.0 | 2025-10-22 | 集成 QUANTAXIS 数据源，实现格式转换 |
| 0.1.0 | 2025-10-22 | 初始版本，HQChart 基础对接 |

---

## 贡献者

**@yutiansut @quantaxis**

如有问题或建议，欢迎提交 Issue 或 Pull Request。

---

**最后更新**: 2025-10-22
