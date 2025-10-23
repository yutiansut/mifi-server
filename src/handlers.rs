/// HQChart API 处理器
/// 作者: @yutiansut @quantaxis
///
/// 实现符合 HQChart NetworkFilter 接口的 API 端点
/// 使用 QUANTAXIS 数据源并转换为 HQChart 格式

use actix_web::{web, HttpResponse, Responder};
use chrono::TimeZone;
use log::{error, info};

use crate::datasource::{MockDataSource, QADataSource};
use crate::models::*;

/// 获取日K线数据
/// GET /api/kline/day?symbol=600000.sh&count=100&right=0
pub async fn get_day_kline(query: web::Query<KLineQuery>) -> impl Responder {
    info!(
        "收到日K线请求: symbol={}, count={:?}, period={:?}, right={:?}",
        query.symbol, query.count, query.period, query.right
    );

    let count = query.count.unwrap_or(100);

    // 使用 QUANTAXIS 模拟数据源
    let datasource = MockDataSource::new();

    // 从 QUANTAXIS 获取数据
    let qa_data = match datasource.get_day_kline(&query.symbol, None, None, Some(count)) {
        Ok(data) => data,
        Err(e) => {
            error!("获取日K线数据失败: {}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "code": -1,
                "error": format!("获取数据失败: {}", e)
            }));
        }
    };

    // 转换为 HQChart 格式
    let hqchart_data: Vec<DayKLine> = qa_data
        .iter()
        .map(|kline| kline.to_hqchart_day_kline())
        .collect();

    let response = DayKLineResponse::new(
        query.symbol.clone(),
        format!("{}[QUANTAXIS]", query.symbol),
        hqchart_data,
    );

    HttpResponse::Ok().json(response)
}

/// 获取分钟K线数据
/// GET /api/kline/minute?symbol=600000.sh&count=240&period=1
pub async fn get_minute_kline(query: web::Query<MinuteKLineQuery>) -> impl Responder {
    info!(
        "收到分钟K线请求: symbol={}, count={:?}, period={:?}",
        query.symbol, query.count, query.period
    );

    let count = query.count.unwrap_or(240);
    let period = query.period.unwrap_or(1); // 默认1分钟

    // 使用 QUANTAXIS 模拟数据源
    let datasource = MockDataSource::new();

    // 从 QUANTAXIS 获取数据
    let qa_data = match datasource.get_minute_kline(&query.symbol, period, None, None, Some(count)) {
        Ok(data) => data,
        Err(e) => {
            error!("获取分钟K线数据失败: {}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "code": -1,
                "error": format!("获取数据失败: {}", e)
            }));
        }
    };

    // 转换为 HQChart 格式
    let hqchart_data: Vec<MinuteKLine> = qa_data
        .iter()
        .map(|kline| kline.to_hqchart_minute_kline())
        .collect();

    let response = MinuteKLineResponse::new(
        query.symbol.clone(),
        format!("{}[QUANTAXIS]", query.symbol),
        hqchart_data,
    );

    HttpResponse::Ok().json(response)
}

/// 获取分时/Tick数据
/// GET /api/quote/minute?symbol=600000.sh
pub async fn get_tick_data(query: web::Query<TickDataQuery>) -> impl Responder {
    info!(
        "收到Tick数据请求: symbol={}, date={:?}",
        query.symbol, query.date
    );

    // 使用 QUANTAXIS 模拟数据源
    let datasource = MockDataSource::new();

    // 从 QUANTAXIS 获取市场数据（包含昨收价）
    let (yclose, qa_data) = match datasource.get_market_data(&query.symbol, None) {
        Ok(data) => data,
        Err(e) => {
            error!("获取分时数据失败: {}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "code": -1,
                "error": format!("获取数据失败: {}", e)
            }));
        }
    };

    // 转换为 HQChart 格式
    let hqchart_data: Vec<MinutePoint> = qa_data
        .iter()
        .map(|market| market.to_hqchart_minute_point())
        .collect();

    // 获取日期
    let date = if !qa_data.is_empty() {
        let dt = chrono::Utc.timestamp_nanos(qa_data[0].datetime);
        let date_str = dt.format("%Y%m%d").to_string();
        date_str.parse::<u32>().unwrap_or(20251022)
    } else {
        query.date.unwrap_or(20251022)
    };

    let response = TickDataResponse::new(
        query.symbol.clone(),
        format!("{}[QUANTAXIS]", query.symbol),
        date,
        yclose,
        hqchart_data,
    );

    HttpResponse::Ok().json(response)
}

/// 健康检查端点
/// GET /health
pub async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "service": "mifi-server",
        "version": "0.1.0"
    }))
}

/// 获取服务器信息
/// GET /api/info
pub async fn get_server_info() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "name": "HQChart Data Server",
        "version": "0.1.0",
        "author": "@yutiansut @quantaxis",
        "endpoints": [
            "/api/kline/day - 日K线数据",
            "/api/kline/minute - 分钟K线数据",
            "/api/quote/minute - Tick/分时数据",
            "/health - 健康检查"
        ]
    }))
}
