/// HQChart 数据模型定义
/// 作者: @yutiansut @quantaxis
///
/// 实现 HQChart 所需的数据格式：
/// 1. 日K线: [date, open, close, high, low, vol, amount]
/// 2. 分钟K线: [date, open, close, high, low, vol, amount, position, time]
/// 3. Tick数据: {symbol, name, date, yclose, minute: [[time, price, vol, amount, avprice]]}

use serde::{Deserialize, Serialize};

/// 日K线数据 - 使用数组格式以匹配 HQChart 要求
/// 格式: [date, open, close, high, low, vol, amount]
pub type DayKLine = (u32, f64, f64, f64, f64, f64, f64);

/// 分钟K线数据 - 使用数组格式
/// 格式: [date, open, close, high, low, vol, amount, position, time]
pub type MinuteKLine = (u32, f64, f64, f64, f64, f64, f64, f64, u32);

/// Tick数据中的分钟数据点
/// 格式: [time, price, vol, amount, avprice]
pub type MinutePoint = (u32, f64, u32, f64, f64);

/// 日K线响应数据结构
#[derive(Debug, Serialize, Deserialize)]
pub struct DayKLineResponse {
    pub code: i32,
    pub symbol: String,
    pub name: String,
    pub ver: f32,  // 协议版本，通常为 2.0
    pub data: Vec<DayKLine>,
}

impl DayKLineResponse {
    pub fn new(symbol: String, name: String, data: Vec<DayKLine>) -> Self {
        Self {
            code: 0,
            symbol,
            name,
            ver: 2.0,
            data,
        }
    }
}

/// 分钟K线响应数据结构
#[derive(Debug, Serialize, Deserialize)]
pub struct MinuteKLineResponse {
    pub code: i32,
    pub symbol: String,
    pub name: String,
    pub ver: f32,
    pub data: Vec<MinuteKLine>,
}

impl MinuteKLineResponse {
    pub fn new(symbol: String, name: String, data: Vec<MinuteKLine>) -> Self {
        Self {
            code: 0,
            symbol,
            name,
            ver: 2.0,
            data,
        }
    }
}

/// 分时/Tick数据响应结构
#[derive(Debug, Serialize, Deserialize)]
pub struct TickDataResponse {
    pub code: i32,
    pub symbol: String,
    pub name: String,
    pub date: u32,        // 交易日期 YYYYMMDD
    pub yclose: f64,      // 昨收价（必需字段）
    pub minute: Vec<MinutePoint>,
}

impl TickDataResponse {
    pub fn new(symbol: String, name: String, date: u32, yclose: f64, minute: Vec<MinutePoint>) -> Self {
        Self {
            code: 0,
            symbol,
            name,
            date,
            yclose,
            minute,
        }
    }
}

/// 实时数据更新响应（Ver 3.0）
#[derive(Debug, Serialize, Deserialize)]
pub struct RealtimeUpdateResponse {
    pub code: i32,
    pub ver: f32,  // 3.0 表示实时更新
    pub symbol: String,
    pub name: String,
    pub data: Vec<DayKLine>,  // 或 MinuteKLine，根据请求类型
}

/// 查询参数结构
#[derive(Debug, Deserialize)]
pub struct KLineQuery {
    pub symbol: String,          // 股票代码，如 "600000.sh"
    #[serde(default)]
    pub count: Option<u32>,      // 请求数量
    #[serde(default)]
    pub period: Option<u32>,     // 周期类型: 0=日线, 1=周线, 2=月线, 3=季线, 4=年线
    #[serde(default)]
    pub right: Option<u32>,      // 复权类型: 0=不复权, 1=前复权, 2=后复权
}

/// 分钟K线查询参数
#[derive(Debug, Deserialize)]
pub struct MinuteKLineQuery {
    pub symbol: String,
    #[serde(default)]
    pub count: Option<u32>,
    #[serde(default)]
    pub period: Option<u32>,     // 分钟周期: 1, 5, 15, 30, 60 等
    #[serde(default)]
    pub right: Option<u32>,
}

/// Tick数据查询参数
#[derive(Debug, Deserialize)]
pub struct TickDataQuery {
    pub symbol: String,
    #[serde(default)]
    pub date: Option<u32>,       // 指定日期 YYYYMMDD，为空则返回最新
}
