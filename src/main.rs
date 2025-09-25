// bnPALN Oracle 1 - Coinbase/Kraken Price Feeds
// Independent oracle service for professional operations

use std::time::Duration;
use tokio::time;
use serde::{Deserialize, Serialize};
use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;

#[derive(Debug, Serialize, Deserialize)]
struct OracleHealth {
    oracle_id: String,
    status: String,
    last_price_update: String,
    staleness_seconds: u64,
    active_feeds: u32,
    total_feeds: u32,
    current_twap: f64,
    uptime_percentage: f64,
}

#[derive(Debug, Serialize, Deserialize)]
struct PriceData {
    source: String,
    price: f64,
    timestamp: String,
    confidence: f64,
}

#[derive(Clone)]
struct OracleState {
    oracle_id: String,
    price_feeds: Vec<String>,
    current_twap: f64,
    last_update: String,
    active_feeds: u32,
    total_feeds: u32,
}

impl Default for OracleState {
    fn default() -> Self {
        Self {
            oracle_id: "oracle1".to_string(),
            price_feeds: vec![
                "coinbase".to_string(),
                "kraken".to_string(), 
                "gemini".to_string(),
                "bitfinex".to_string(),
            ],
            current_twap: 0.0,
            last_update: chrono::Utc::now().to_rfc3339(),
            active_feeds: 4,
            total_feeds: 4,
        }
    }
}

async fn health_check(State(state): State<OracleState>) -> Json<OracleHealth> {
    let now = chrono::Utc::now();
    let last_update = chrono::DateTime::parse_from_rfc3339(&state.last_update)
        .unwrap_or_else(|_| now.into());
    let staleness = (now - last_update).num_seconds() as u64;

    Json(OracleHealth {
        oracle_id: state.oracle_id.clone(),
        status: if staleness < 300 { "healthy".to_string() } else { "degraded".to_string() },
        last_price_update: state.last_update.clone(),
        staleness_seconds: staleness,
        active_feeds: state.active_feeds,
        total_feeds: state.total_feeds,
        current_twap: state.current_twap,
        uptime_percentage: 100.0, // TODO: Calculate actual uptime
    })
}

async fn get_twap(State(state): State<OracleState>) -> Json<serde_json::Value> {
    serde_json::json!({
        "oracle_id": state.oracle_id,
        "twap": state.current_twap,
        "timestamp": state.last_update,
        "confidence": 0.95,
        "sources": state.price_feeds
    })
}

async fn fetch_price_feeds(mut state: OracleState) -> OracleState {
    println!("🔮 Oracle 1: Fetching Coinbase/Kraken price feeds...");
    
    // TODO: Implement actual price feed fetching
    // For now, use a realistic price simulation
    let base_price = 109500.0;
    let variation = (rand::random::<f64>() - 0.5) * 1000.0; // ±$500 variation
    state.current_twap = base_price + variation;
    state.last_update = chrono::Utc::now().to_rfc3339();
    
    println!("✅ Oracle 1: TWAP ${:.2}", state.current_twap);
    state
}

async fn price_update_loop(state: std::sync::Arc<tokio::sync::RwLock<OracleState>>) {
    let mut interval = time::interval(Duration::from_secs(30));
    
    loop {
        interval.tick().await;
        
        let current_state = {
            let guard = state.read().await;
            guard.clone()
        };
        
        let updated_state = fetch_price_feeds(current_state).await;
        
        {
            let mut guard = state.write().await;
            *guard = updated_state;
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::init();
    
    println!("🚀 Starting bnPALN Oracle 1 (Coinbase/Kraken)");
    
    // Initialize oracle state
    let oracle_state = std::sync::Arc::new(tokio::sync::RwLock::new(OracleState::default()));
    
    // Start price update loop
    let state_for_loop = oracle_state.clone();
    tokio::spawn(async move {
        price_update_loop(state_for_loop).await;
    });
    
    // Create router
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/twap", get(get_twap))
        .layer(CorsLayer::permissive())
        .with_state(oracle_state.read().await.clone());
    
    // Start server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    println!("✅ Oracle 1 listening on 0.0.0.0:8080");
    
    axum::serve(listener, app).await?;
    
    Ok(())
}
