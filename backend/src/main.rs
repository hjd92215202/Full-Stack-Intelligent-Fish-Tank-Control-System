mod state;
mod mqtt;
mod api;
mod monitor;

use std::sync::Arc;
use tokio::sync::RwLock;
use state::AppState;
use tracing_subscriber;
use dotenv::dotenv;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();

    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Create shared state
    let app_state = Arc::new(RwLock::new(AppState::default()));

    // Setup MQTT
    let _mqtt_client = mqtt::setup_mqtt(app_state.clone()).await?;

    // Start monitor task
    monitor::start_monitor(app_state.clone()).await;

    // Create router
    let app = api::create_router(app_state);

    // Start server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("Server listening on 0.0.0.0:3000");

    axum::serve(listener, app).await?;

    Ok(())
}
