use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use serde::Serialize;

use crate::db;
use crate::telemetry::{collect_telemetry, SystemTelemetry};
use crate::AppState;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
    pub version: &'static str,
    pub timestamp: String,
    pub db_ok: bool,
    pub events_count: i64,
    pub system: SystemTelemetry,
}

pub async fn health_handler(
    State(state): State<AppState>,
) -> (StatusCode, Json<HealthResponse>) {
    let (db_ok, events_count) = match db::count_events(&state.db).await {
        Ok(c) => (true, c),
        Err(_) => (false, -1),
    };

    let status_code = if db_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    let body = HealthResponse {
        status: if db_ok { "ok" } else { "degraded" },
        service: "mini-siem",
        version: env!("CARGO_PKG_VERSION"),
        timestamp: Utc::now().to_rfc3339(),
        db_ok,
        events_count,
        system: collect_telemetry(),
    };

    (status_code, Json(body))
}
