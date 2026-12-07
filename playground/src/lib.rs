use std::{net::SocketAddr, sync::Arc};

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use tower_http::services::ServeDir;

#[derive(Debug, Deserialize)]
struct Cursor {
    anchor: usize,
    position: usize,
}

#[derive(Clone)]
struct AppState {
    initial_source: Arc<str>,
}

pub async fn run_playground(addr: SocketAddr) -> Result<(), Box<dyn std::error::Error>> {
    let frontend_dir = "./playground/frontend/";

    let initial_source: Arc<str> = Arc::from(std::fs::read_to_string("examples/main.ae")?);

    let state = AppState { initial_source };

    let app = Router::new()
        .route("/api/init", get(initialize))
        .route("/api/analysis", post(analyze_code))
        .route("/api/compile", post(compile_code))
        .route("/api/options", get(get_options).put(update_options))
        .fallback_service(ServeDir::new(frontend_dir))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(addr).await?;

    println!("Server started at http://{}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}

#[derive(Debug, Serialize)]
struct InitResponse {
    source: String,
}

async fn initialize(State(state): State<AppState>) -> Result<Json<InitResponse>, StatusCode> {
    todo!()
}

#[derive(Debug, Deserialize)]
struct OptionsRequest {}

#[derive(Debug, Serialize)]
struct OptionsResponse {}

async fn get_options(State(state): State<AppState>) -> Json<OptionsResponse> {
    todo!()
}

async fn update_options(
    State(state): State<AppState>,
    Json(request): Json<OptionsRequest>,
) -> Result<Json<OptionsResponse>, StatusCode> {
    todo!()
}

#[derive(Debug, Deserialize)]
struct AnalysisRequest {
    source: String,
    cursors: Vec<Cursor>,
}

#[derive(Debug, Serialize)]
struct AnalysisResponse {
    success: bool,
}

async fn analyze_code(
    State(state): State<AppState>,
    Json(request): Json<AnalysisRequest>,
) -> Result<Json<AnalysisResponse>, StatusCode> {
    todo!()
}

#[derive(Deserialize)]
pub struct CompileRequest {}

#[derive(Serialize)]
pub struct CompileResponse {}

async fn compile_code(Json(_request): Json<CompileRequest>) -> Json<CompileResponse> {
    Json(CompileResponse {})
}
