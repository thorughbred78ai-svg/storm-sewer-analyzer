// SS-1DHA 雨水下水道一維水理分析 — Rust axum 單一服務
// 前端內嵌 binary；案件資料（proj + rows）經 /api/state 後端持久化。

// 全域記憶體分配器：mimalloc（可用 --no-default-features 關閉）。
#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

use axum::{
    body::Bytes,
    http::StatusCode,
    response::{Html, IntoResponse, Json},
    routing::get,
    Router,
};
use serde_json::{json, Value};
use std::path::PathBuf;

const INDEX: &str = include_str!("index.html");
const MAX_BYTES: usize = 10 * 1024 * 1024;

fn state_path() -> PathBuf {
    let dir = std::env::var("DATA_DIR").unwrap_or_else(|_| "data".to_string());
    PathBuf::from(dir).join("state.json")
}

async fn index() -> Html<&'static str> {
    Html(INDEX)
}

async fn health() -> Json<Value> {
    Json(json!({"status": "ok", "service": "storm-sewer-analyzer"}))
}

async fn get_state() -> impl IntoResponse {
    match tokio::fs::read(state_path()).await {
        Ok(bytes) => (StatusCode::OK, [("content-type", "application/json")], bytes).into_response(),
        Err(_) => (StatusCode::NOT_FOUND, Json(json!({"error": "no state"}))).into_response(),
    }
}

async fn put_state(body: Bytes) -> impl IntoResponse {
    if body.len() > MAX_BYTES {
        return (StatusCode::PAYLOAD_TOO_LARGE, Json(json!({"error": "too large"}))).into_response();
    }
    let value: Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({"error": "invalid json"}))).into_response(),
    };
    // 基本結構驗證：須含 rows 陣列，避免寫入任意資料
    let valid = value.get("rows").map(|v| v.is_array()).unwrap_or(false);
    if !valid {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "missing rows"}))).into_response();
    }
    let path = state_path();
    if let Some(parent) = path.parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }
    let tmp = path.with_extension("json.tmp");
    if tokio::fs::write(&tmp, &body).await.is_err() || tokio::fs::rename(&tmp, &path).await.is_err() {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "write failed"}))).into_response();
    }
    (StatusCode::OK, Json(json!({"status": "saved", "bytes": body.len()}))).into_response()
}

async fn delete_state() -> impl IntoResponse {
    let _ = tokio::fs::remove_file(state_path()).await;
    (StatusCode::OK, Json(json!({"status": "cleared"})))
}



// ---- Batch A flagship parity: local AI gate + evidence labelling ----
// Start/stop toggles only this service's AI gate (shared Ollama untouched).
// Load/temperature: >=90C defers, >=85C downshifts (see ai_status.rs);
// unreadable load/temperature is cannot_judge, never "idle/safe".
mod ai_status;
mod swmm;
static AI_GATE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_status::status_json(
        AI_GATE.load(std::sync::atomic::Ordering::Relaxed)))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(true, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(false, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "schema": "tw-evidence-label/1",
        "evidence_classes": ["observed","satellite","model","registry",
                             "statistics","cannot_judge"],
        "pmtiles": "cannot_judge",
        "pmtiles_note_zh": "本套尚未整合 PMTiles 單檔圖磚，明示 cannot_judge，不假造；既有圖層/格式維持原狀",
        "pmtiles_note_en": "PMTiles single-file tiles are not integrated in this package yet: declared cannot_judge, never fabricated; existing layers/formats unchanged",
        "cannot_judge_note": "cannot_judge 不代表安全/良好；缺資料不臆測",
        "creator": "HHHuang", "license": "MIT"
    }))
}


async fn swmm_info_h() -> Json<Value> { Json(swmm::info()) }
async fn swmm_export_h(body: Bytes) -> impl IntoResponse {
    let value: Value = match serde_json::from_slice(&body) {
        Ok(v) => v, Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({"error":"invalid json","status":"cannot_judge"}))).into_response(),
    };
    let rows = value.get("rows").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    match swmm::export_inp(&rows) {
        Ok(inp) => (StatusCode::OK, [("content-type","text/plain; charset=utf-8"),
            ("content-disposition","attachment; filename=storm-sewer.inp")], inp).into_response(),
        Err(errs) => (StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"status":"cannot_judge","errors":errs,
                "note":"missing data is never fabricated; cannot_judge is not safe/compliant"}))).into_response(),
    }
}
async fn swmm_validate_h(body: Bytes) -> Json<Value> {
    Json(swmm::validate_inp(&String::from_utf8_lossy(&body)))
}
async fn profile_svg_h(body: Bytes) -> impl IntoResponse {
    let value: Value = match serde_json::from_slice(&body) {
        Ok(v) => v, Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({"error":"invalid json","status":"cannot_judge"}))).into_response(),
    };
    let rows = value.get("rows").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    match swmm::profile_svg(&rows) {
        Ok(svg) => (StatusCode::OK, [("content-type","image/svg+xml; charset=utf-8")], svg).into_response(),
        Err(errs) => (StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"status":"cannot_judge","errors":errs}))).into_response(),
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/api/ai/status", axum::routing::get(ai_status_h)).route("/api/ai/start", axum::routing::post(ai_start_h)).route("/api/ai/stop", axum::routing::post(ai_stop_h)).route("/api/evidence", axum::routing::get(evidence_h))
        .route("/", get(index))
        .route("/api/health", get(health))
        .route("/api/state", get(get_state).put(put_state).delete(delete_state))
        .route("/api/swmm/info", get(swmm_info_h))
        .route("/api/swmm/export", axum::routing::post(swmm_export_h))
        .route("/api/swmm/validate", axum::routing::post(swmm_validate_h))
        .route("/api/analysis/profile.svg", axum::routing::post(profile_svg_h));
    let addr = service_core::bind_from_env(8899);
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    println!("storm-sewer-analyzer listening on http://{addr}");
    let activity = std::sync::Arc::new(service_core::Activity::new());
    let idle_secs = service_core::idle_secs_from_env();
    let app = service_core::runtime::with_activity_tracking(app, activity.clone());
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(service_core::runtime::shutdown_signal(activity, idle_secs))
        .await { eprintln!("error: server failed: {e }"); std::process::exit(1); }
}
