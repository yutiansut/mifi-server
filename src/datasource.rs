/// QUANTAXIS 数据源接口
/// 作者: @yutiansut @quantaxis
///
/// 提供从 QUANTAXIS 系统获取数据的接口

use crate::qadata::{QAKlineData, QAMarketData, QATickData};
use chrono::{Local, NaiveDate, Timelike};
use log::{info, warn};

/// QUANTAXIS 数据源特征
pub trait QADataSource {
    /// 获取日K线数据
    fn get_day_kline(
        &self,
        symbol: &str,
        start_date: Option<NaiveDate>,
        end_date: Option<NaiveDate>,
        count: Option<u32>,
    ) -> Result<Vec<QAKlineData>, String>;

    /// 获取分钟K线数据
    fn get_minute_kline(
        &self,
        symbol: &str,
        period: u32,
        start_datetime: Option<i64>,
        end_datetime: Option<i64>,
        count: Option<u32>,
    ) -> Result<Vec<QAKlineData>, String>;

    /// 获取Tick数据
    fn get_tick_data(
        &self,
        symbol: &str,
        date: Option<NaiveDate>,
    ) -> Result<Vec<QATickData>, String>;

    /// 获取市场行情数据（用于分时图）
    fn get_market_data(
        &self,
        symbol: &str,
        date: Option<NaiveDate>,
    ) -> Result<(f64, Vec<QAMarketData>), String>; // 返回 (昨收价, 分时数据)
}

/// 模拟数据源（用于测试和演示）
pub struct MockDataSource;

impl MockDataSource {
    pub fn new() -> Self {
        info!("初始化模拟数据源");
        Self
    }

    /// 生成模拟日K线数据
    fn generate_mock_day_kline(&self, symbol: &str, count: u32) -> Vec<QAKlineData> {
        info!("生成 {} 条日K线数据，股票: {}", count, symbol);
        let mut data = Vec::new();
        let base_price = 10.0;
        let now = Local::now();

        for i in 0..count {
            let days_ago = count - i - 1;
            let date = now.date_naive() - chrono::Duration::days(days_ago as i64);
            let datetime_nanos = date
                .and_hms_opt(0, 0, 0)
                .unwrap()
                .and_local_timezone(Local)
                .unwrap()
                .timestamp_nanos_opt()
                .unwrap_or(0);

            let open = base_price + (i as f64) * 0.05;
            let close = open + 0.10;
            let high = close + 0.15;
            let low = open - 0.05;
            let volume = 1000000.0 + (i as f64) * 10000.0;
            let amount = volume * close;

            data.push(QAKlineData {
                datetime: datetime_nanos,
                symbol: symbol.to_string(),
                code: symbol.split('.').next().unwrap_or("").to_string(),
                open,
                high,
                low,
                close,
                volume,
                amount,
                frequency: "1d".to_string(),
            });
        }

        data
    }

    /// 生成模拟分钟K线数据
    fn generate_mock_minute_kline(&self, symbol: &str, period: u32, count: u32) -> Vec<QAKlineData> {
        info!("生成 {} 条{}分钟K线数据，股票: {}", count, period, symbol);
        let mut data = Vec::new();
        let base_price = 10.0;
        let now = Local::now();
        let today = now.date_naive();

        // 开盘时间 9:30
        let mut current_time = today
            .and_hms_opt(9, 30, 0)
            .unwrap()
            .and_local_timezone(Local)
            .unwrap();

        for i in 0..count {
            let datetime_nanos = current_time.timestamp_nanos_opt().unwrap_or(0);

            let open = base_price + (i as f64) * 0.01;
            let close = open + 0.02;
            let high = close + 0.03;
            let low = open - 0.01;
            let volume = 10000.0 + (i as f64) * 100.0;
            let amount = volume * close;

            data.push(QAKlineData {
                datetime: datetime_nanos,
                symbol: symbol.to_string(),
                code: symbol.split('.').next().unwrap_or("").to_string(),
                open,
                high,
                low,
                close,
                volume,
                amount,
                frequency: format!("{}min", period),
            });

            // 增加时间（考虑午休）
            current_time = current_time + chrono::Duration::minutes(period as i64);
            let hour = current_time.hour();
            let minute = current_time.minute();

            // 跳过午休时间 11:30-13:00
            if hour == 11 && minute >= 30 {
                current_time = today
                    .and_hms_opt(13, 0, 0)
                    .unwrap()
                    .and_local_timezone(Local)
                    .unwrap();
            }

            // 超过收盘时间停止
            if hour >= 15 {
                break;
            }
        }

        data
    }

    /// 生成模拟市场数据（分时图）
    fn generate_mock_market_data(&self, symbol: &str) -> (f64, Vec<QAMarketData>) {
        info!("生成分时数据，股票: {}", symbol);
        let yclose = 10.50; // 昨收价
        let mut data = Vec::new();
        let now = Local::now();
        let today = now.date_naive();

        // 开盘时间 9:30
        let mut current_time = today
            .and_hms_opt(9, 30, 0)
            .unwrap()
            .and_local_timezone(Local)
            .unwrap();

        for i in 0..240 {
            let datetime_nanos = current_time.timestamp_nanos_opt().unwrap_or(0);

            let price = yclose + (i as f64) * 0.005;
            let volume = 1000.0 + (i % 100) as f64 * 10.0;
            let amount = price * volume;
            let avg = yclose + (i as f64) * 0.003;

            data.push(QAMarketData {
                datetime: datetime_nanos,
                symbol: symbol.to_string(),
                code: symbol.split('.').next().unwrap_or("").to_string(),
                open: yclose,
                high: price + 0.1,
                low: price - 0.1,
                close: price,
                volume,
                amount,
                tradestatus: 1,
                preclose: yclose,
                avg,
            });

            // 增加1分钟
            current_time = current_time + chrono::Duration::minutes(1);
            let hour = current_time.hour();
            let minute = current_time.minute();

            // 跳过午休时间
            if hour == 11 && minute >= 30 {
                current_time = today
                    .and_hms_opt(13, 0, 0)
                    .unwrap()
                    .and_local_timezone(Local)
                    .unwrap();
            }

            // 超过收盘时间停止
            if hour >= 15 {
                break;
            }
        }

        (yclose, data)
    }
}

impl QADataSource for MockDataSource {
    fn get_day_kline(
        &self,
        symbol: &str,
        _start_date: Option<NaiveDate>,
        _end_date: Option<NaiveDate>,
        count: Option<u32>,
    ) -> Result<Vec<QAKlineData>, String> {
        let count = count.unwrap_or(100);
        Ok(self.generate_mock_day_kline(symbol, count))
    }

    fn get_minute_kline(
        &self,
        symbol: &str,
        period: u32,
        _start_datetime: Option<i64>,
        _end_datetime: Option<i64>,
        count: Option<u32>,
    ) -> Result<Vec<QAKlineData>, String> {
        let count = count.unwrap_or(240);
        Ok(self.generate_mock_minute_kline(symbol, period, count))
    }

    fn get_tick_data(
        &self,
        symbol: &str,
        _date: Option<NaiveDate>,
    ) -> Result<Vec<QATickData>, String> {
        // 模拟数据源暂不实现 Tick 数据
        warn!("模拟数据源不支持 Tick 数据，返回空数组");
        Ok(Vec::new())
    }

    fn get_market_data(
        &self,
        symbol: &str,
        _date: Option<NaiveDate>,
    ) -> Result<(f64, Vec<QAMarketData>), String> {
        Ok(self.generate_mock_market_data(symbol))
    }
}

/// HTTP 数据源（从 QUANTAXIS HTTP API 获取数据）
/// 预留接口，待实现
pub struct HttpDataSource {
    base_url: String,
}

impl HttpDataSource {
    pub fn new(base_url: String) -> Self {
        info!("初始化 HTTP 数据源: {}", base_url);
        Self { base_url }
    }
}

impl QADataSource for HttpDataSource {
    fn get_day_kline(
        &self,
        _symbol: &str,
        _start_date: Option<NaiveDate>,
        _end_date: Option<NaiveDate>,
        _count: Option<u32>,
    ) -> Result<Vec<QAKlineData>, String> {
        // TODO: 实现 HTTP 请求
        Err("HTTP 数据源待实现".to_string())
    }

    fn get_minute_kline(
        &self,
        _symbol: &str,
        _period: u32,
        _start_datetime: Option<i64>,
        _end_datetime: Option<i64>,
        _count: Option<u32>,
    ) -> Result<Vec<QAKlineData>, String> {
        // TODO: 实现 HTTP 请求
        Err("HTTP 数据源待实现".to_string())
    }

    fn get_tick_data(
        &self,
        _symbol: &str,
        _date: Option<NaiveDate>,
    ) -> Result<Vec<QATickData>, String> {
        // TODO: 实现 HTTP 请求
        Err("HTTP 数据源待实现".to_string())
    }

    fn get_market_data(
        &self,
        _symbol: &str,
        _date: Option<NaiveDate>,
    ) -> Result<(f64, Vec<QAMarketData>), String> {
        // TODO: 实现 HTTP 请求
        Err("HTTP 数据源待实现".to_string())
    }
}
