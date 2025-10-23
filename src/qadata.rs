/// QUANTAXIS 数据结构定义
/// 作者: @yutiansut @quantaxis
///
/// 基于 QUANTAXIS/qars2 项目的数据格式定义

use chrono::{TimeZone, Utc};
use serde::{Deserialize, Serialize};

use crate::models::{DayKLine, MinuteKLine, MinutePoint};

/// QUANTAXIS K线数据结构
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
    pub frequency: String,  // "1min", "5min", "1h", "1d", etc.
}

/// QUANTAXIS 市场行情数据结构
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
    pub preclose: f64,      // 昨收价
    pub avg: f64,           // 均价
}

/// QUANTAXIS Tick 数据结构
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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

impl QAKlineData {
    pub fn new(symbol: String, code: String, datetime: i64, frequency: String) -> Self {
        Self {
            datetime,
            symbol,
            code,
            open: 0.0,
            high: 0.0,
            low: 0.0,
            close: 0.0,
            volume: 0.0,
            amount: 0.0,
            frequency,
        }
    }

    /// 转换为 HQChart 日K线格式
    /// 格式: [date, open, close, high, low, vol, amount]
    pub fn to_hqchart_day_kline(&self) -> DayKLine {
        let date = self.datetime_to_date_int();
        (
            date,
            self.open,
            self.close,
            self.high,
            self.low,
            self.volume,
            self.amount,
        )
    }

    /// 转换为 HQChart 分钟K线格式
    /// 格式: [date, open, close, high, low, vol, amount, position, time]
    pub fn to_hqchart_minute_kline(&self) -> MinuteKLine {
        let (date, time) = self.datetime_to_date_time_int();
        (
            date,
            self.open,
            self.close,
            self.high,
            self.low,
            self.volume,
            self.amount,
            0.0,  // position (期货持仓，股票为0)
            time,
        )
    }

    /// 将纳秒时间戳转换为日期整数 YYYYMMDD
    fn datetime_to_date_int(&self) -> u32 {
        let dt = Utc.timestamp_nanos(self.datetime);
        let date_str = dt.format("%Y%m%d").to_string();
        date_str.parse::<u32>().unwrap_or(0)
    }

    /// 将纳秒时间戳转换为日期和时间整数 (YYYYMMDD, HHMM)
    fn datetime_to_date_time_int(&self) -> (u32, u32) {
        let dt = Utc.timestamp_nanos(self.datetime);
        let date_str = dt.format("%Y%m%d").to_string();
        let time_str = dt.format("%H%M").to_string();
        let date = date_str.parse::<u32>().unwrap_or(0);
        let time = time_str.parse::<u32>().unwrap_or(0);
        (date, time)
    }
}

impl QAMarketData {
    pub fn new(symbol: String, code: String, datetime: i64) -> Self {
        Self {
            datetime,
            symbol,
            code,
            open: 0.0,
            high: 0.0,
            low: 0.0,
            close: 0.0,
            volume: 0.0,
            amount: 0.0,
            tradestatus: 0,
            preclose: 0.0,
            avg: 0.0,
        }
    }

    /// 转换为 HQChart 分时数据点格式
    /// 格式: [time, price, vol, amount, avprice]
    pub fn to_hqchart_minute_point(&self) -> MinutePoint {
        let time = self.datetime_to_time_int();
        (
            time,
            self.close,
            self.volume as u32,
            self.amount,
            self.avg,
        )
    }

    /// 将纳秒时间戳转换为时间整数 HHMM
    fn datetime_to_time_int(&self) -> u32 {
        let dt = Utc.timestamp_nanos(self.datetime);
        let time_str = dt.format("%H%M").to_string();
        time_str.parse::<u32>().unwrap_or(0)
    }
}

impl QATickData {
    pub fn new(symbol: String, code: String, datetime: i64) -> Self {
        Self {
            datetime,
            symbol,
            code,
            price: 0.0,
            volume: 0.0,
            direction: 0,
            orderid: String::new(),
            tradeid: String::new(),
        }
    }

    /// 转换为 HQChart 分时数据点格式
    /// 格式: [time, price, vol, amount, avprice]
    pub fn to_hqchart_minute_point(&self) -> MinutePoint {
        let time = self.datetime_to_time_int();
        let amount = self.price * self.volume;
        (
            time,
            self.price,
            self.volume as u32,
            amount,
            self.price, // 使用当前价格作为均价的近似值
        )
    }

    /// 将纳秒时间戳转换为时间整数 HHMM
    fn datetime_to_time_int(&self) -> u32 {
        let dt = Utc.timestamp_nanos(self.datetime);
        let time_str = dt.format("%H%M").to_string();
        time_str.parse::<u32>().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kline_to_hqchart_day() {
        let kline = QAKlineData {
            datetime: 1729555200000000000, // 2024-10-22 00:00:00 UTC
            symbol: "600000.sh".to_string(),
            code: "600000".to_string(),
            open: 10.0,
            high: 11.0,
            low: 9.5,
            close: 10.5,
            volume: 1000000.0,
            amount: 10500000.0,
            frequency: "1d".to_string(),
        };

        let day_kline = kline.to_hqchart_day_kline();
        assert_eq!(day_kline.0, 20241022); // date
        assert_eq!(day_kline.1, 10.0);     // open
        assert_eq!(day_kline.2, 10.5);     // close
    }

    #[test]
    fn test_kline_to_hqchart_minute() {
        let kline = QAKlineData {
            datetime: 1729555200000000000, // 2024-10-22 00:00:00 UTC
            symbol: "600000.sh".to_string(),
            code: "600000".to_string(),
            open: 10.0,
            high: 11.0,
            low: 9.5,
            close: 10.5,
            volume: 10000.0,
            amount: 105000.0,
            frequency: "1min".to_string(),
        };

        let minute_kline = kline.to_hqchart_minute_kline();
        assert_eq!(minute_kline.0, 20241022); // date
        assert_eq!(minute_kline.8, 0);        // time (00:00)
    }
}
