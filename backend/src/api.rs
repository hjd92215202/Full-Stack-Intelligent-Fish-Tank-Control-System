use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::state::AppState;
use tracing::info;

#[derive(Debug, Serialize, Deserialize)]
pub struct CommandRequest {
    pub action: String, // "pump_force_off", "pump_force_on", "emergency_lock", "auto_mode"
    pub token: String,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

pub fn create_router(state: Arc<RwLock<AppState>>) -> Router {
    Router::new()
        .route("/api/state", get(get_state))
        .route("/api/command", post(post_command))
        .route("/health", get(health_check))
        .with_state(state)
}

async fn get_state(
    State(state): State<Arc<RwLock<AppState>>>,
) -> impl IntoResponse {
    let state = state.read().await;
    Json(ApiResponse {
        success: true,
        data: Some(state.clone()),
        error: None,
    })
}

async fn post_command(
    State(state): State<Arc<RwLock<AppState>>>,
    Json(req): Json<CommandRequest>,
) -> impl IntoResponse {
    // Simple token validation (in production, use proper JWT)
    let valid_token = std::env::var("API_TOKEN").unwrap_or_else(|_| "secret123".to_string());
    if req.token != valid_token {
        return (
            StatusCode::UNAUTHORIZED,
            Json(ApiResponse::<()> {
                success: false,
                data: None,
                error: Some("Invalid token".to_string()),
            }),
        );
    }

    let mut state = state.write().await;

    match req.action.as_str() {
        "pump_force_off" => {
            state.pump_active = false;
            state.auto_mode = false;
            info!("Command: pump force off");
            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some("Pump forced off".to_string()),
                    error: None,
                }),
            )
        }
        "pump_force_on" => {
            state.pump_active = true;
            state.auto_mode = false;
            info!("Command: pump force on");
            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some("Pump forced on".to_string()),
                    error: None,
                }),
            )
        }
        "emergency_lock" => {
            state.emergency_locked = true;
            state.pump_active = false;
            info!("Command: emergency lock activated");
            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some("Emergency lock activated".to_string()),
                    error: None,
                }),
            )
        }
        "auto_mode" => {
            state.auto_mode = true;
            info!("Command: auto mode enabled");
            (
                StatusCode::OK,
                Json(ApiResponse {
                    success: true,
                    data: Some("Auto mode enabled".to_string()),
                    error: None,
                }),
            )
        }
        _ => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<()> {
                success: false,
                data: None,
                error: Some("Unknown action".to_string()),
            }),
        ),
    }
}

async fn health_check() -> impl IntoResponse {
    Json(ApiResponse {
        success: true,
        data: Some("OK".to_string()),
        error: None,
    })
}
