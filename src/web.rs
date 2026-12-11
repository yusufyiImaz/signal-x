//! # web
//! Axum tabanli web sunucusu modulu.
//! REST API endpointlerini ve statik dosya servisini yonetir.

use axum::{
    extract::Json,
    routing::{get, post},
    Router,
};
use colored::Colorize;
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use std::net::SocketAddr;
use tower_http::services::ServeDir;

use crate::discovery;
use crate::os_detect;
use crate::report;
use crate::scanner;

/// Port tarama istegi icin JSON yapisi.
#[derive(Deserialize)]
pub struct ScanRequest {
    /// Hedef IP adresi
    pub target: String,
    /// Tarama baslangic portu
    pub start_port: u16,
    /// Tarama bitis portu
    pub end_port: u16,
    /// Timeout suresi ms (varsayilan 200)
    #[serde(default = "default_timeout")]
    pub timeout_ms: u64,
}

fn default_timeout() -> u64 {
    200
}

/// Port tarama yaniti icin JSON yapisi.
#[derive(Serialize)]
pub struct ScanResponse {
    pub success: bool,
    pub target: String,
    pub open_ports: Vec<scanner::PortResult>,
    pub os_guess: String,
    pub security_score: String,
    pub report_md: String,
}

/// Coklu hedef tarama istegi icin JSON yapisi.
#[derive(Deserialize)]
pub struct MultiScanRequest {
    /// Hedef IP adresleri
    pub targets: Vec<String>,
    pub start_port: u16,
    pub end_port: u16,
    #[serde(default = "default_timeout")]
    pub timeout_ms: u64,
}

/// Coklu hedef tarama yaniti icin JSON yapisi.
#[derive(Serialize)]
pub struct MultiScanResponse {
    pub success: bool,
    pub results: Vec<ScanResponse>,
}

/// Ag tarama istegi icin JSON yapisi.
#[derive(Deserialize)]
pub struct NetworkScanRequest {
    pub base_ip: String,
    pub start: u8,
    pub end: u8,
}

/// Ag tarama yaniti icin JSON yapisi.
#[derive(Serialize)]
pub struct NetworkScanResponse {
    pub success: bool,
    pub devices: Vec<discovery::Device>,
}

/// Tek bir hedefi tarar ve yanit yapisini olusturur.
async fn scan_target(
    target: String,
    start_port: u16,
    end_port: u16,
    timeout_ms: u64,
) -> ScanResponse {
    let ip: IpAddr = match target.parse() {
        Ok(ip) => ip,
        Err(_) => {
            return ScanResponse {
                success: false,
                target,
                open_ports: vec![],
                os_guess: String::new(),
                security_score: String::new(),
                report_md: "Gecersiz IP adresi".to_string(),
            };
        }
    };
    let open_ports = scanner::scan_range(ip, start_port, end_port, timeout_ms).await;
    let os_guess = os_detect::guess_os(ip).await;
    let security_score = report::security_score(&open_ports);
    let report_md = report::generate_markdown(&target, &open_ports, &os_guess, &security_score);
    ScanResponse {
        success: true,
        target,
        open_ports,
        os_guess,
        security_score,
        report_md,
    }
}

/// POST /api/scan endpoint handler.
async fn handle_scan(Json(body): Json<ScanRequest>) -> Json<ScanResponse> {
    let target = body.target;
    let response = scan_target(target, body.start_port, body.end_port, body.timeout_ms).await;
    Json(response)
}

/// POST /api/multiscan endpoint handler. Hedefleri sirayla tarar.
async fn handle_multiscan(Json(body): Json<MultiScanRequest>) -> Json<MultiScanResponse> {
    let mut results = vec![];
    for target in body.targets {
        let result = scan_target(target, body.start_port, body.end_port, body.timeout_ms).await;
        results.push(result);
    }
    Json(MultiScanResponse {
        success: true,
        results,
    })
}

/// POST /api/network endpoint handler.
async fn handle_network_scan(Json(body): Json<NetworkScanRequest>) -> Json<NetworkScanResponse> {
    let devices = discovery::scan_network(&body.base_ip, body.start, body.end).await;
    Json(NetworkScanResponse {
        success: true,
        devices,
    })
}

/// GET /api/health endpoint handler.
async fn handle_health() -> &'static str {
    "Signal-X calisiyor!"
}

/// Web sunucusunu baslatir.
/// Varsayilan olarak yalnizca bu bilgisayardan erisilir (127.0.0.1).
/// Docker icinde SIGNALX_HOST=0.0.0.0 ile dis baglantiya acilir.
pub async fn start() {
    println!("{}", "Signal-X v1.0.0 Baslatiliyor...".bright_cyan());
    let app = Router::new()
        .route("/api/scan", post(handle_scan))
        .route("/api/multiscan", post(handle_multiscan))
        .route("/api/network", post(handle_network_scan))
        .route("/api/health", get(handle_health))
        .fallback_service(ServeDir::new("static"));
    let host = std::env::var("SIGNALX_HOST")
        .ok()
        .and_then(|h| h.parse::<IpAddr>().ok())
        .unwrap_or(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));
    let addr = SocketAddr::new(host, 3000);
    println!("Panel: {}", format!("http://{}", addr).bright_green());
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
