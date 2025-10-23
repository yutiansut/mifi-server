/// HQChart 数据服务器
/// 作者: @yutiansut @quantaxis
///
/// 提供符合 HQChart 格式的行情数据 API 接口
/// 对接 QUANTAXIS 行情数据系统

mod datasource;
mod handlers;
mod models;
mod qadata;

use actix_cors::Cors;
use actix_web::{middleware, web, App, HttpServer};
use log::info;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // 初始化日志
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    // 服务器配置
    let bind_address = "0.0.0.0:8088";

    info!("=================================================");
    info!("HQChart 数据服务器启动中...");
    info!("作者: @yutiansut @quantaxis");
    info!("监听地址: {}", bind_address);
    info!("=================================================");

    // 启动 HTTP 服务器
    HttpServer::new(|| {
        // 配置 CORS - 允许 HQChart 从浏览器访问
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            // 启用日志中间件
            .wrap(middleware::Logger::default())
            // 启用 CORS
            .wrap(cors)
            // 注册路由
            .route("/health", web::get().to(handlers::health_check))
            .route("/api/info", web::get().to(handlers::get_server_info))
            .route("/api/kline/day", web::get().to(handlers::get_day_kline))
            .route("/api/kline/minute", web::get().to(handlers::get_minute_kline))
            .route("/api/quote/minute", web::get().to(handlers::get_tick_data))
    })
    .bind(bind_address)?
    .run()
    .await
}

