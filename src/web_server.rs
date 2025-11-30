use colored::Colorize;

use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use serde_json::json;
use std::{collections::HashMap, path::PathBuf, sync::Arc};
use tokio::sync::Mutex;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, services::ServeDir};

use crate::{
    analysis::GraphAnalyzer,
    csv_loader::CsvData,
    database::GraphDatabase,
    graph::{GraphBuilder, GraphData},
};

// Application state
#[derive(Default)]
pub struct AppState {
    csv_data: Option<CsvData>,
    graph_builder: Option<GraphBuilder>,
    graph_data: Option<GraphData>,
}

type SharedState = Arc<Mutex<AppState>>;

pub async fn start_server(port: u16, csv_file: Option<PathBuf>) -> anyhow::Result<()> {
    let state = Arc::new(Mutex::new(AppState::default()));

    // Load CSV file if provided
    if let Some(csv_path) = csv_file {
        let csv_data = CsvData::from_file(csv_path)?;
        let mut app_state = state.lock().await;
        app_state.csv_data = Some(csv_data);
        println!("✅ CSV file loaded successfully");
    }

    let app = Router::new()
        // Static file serving
        .nest_service("/", ServeDir::new("static"))
        // API routes
        .route("/api/upload-csv", post(upload_csv))
        .route("/api/build-graph", post(build_graph))
        .route("/api/shortest-path", post(find_shortest_path))
        .route("/api/graph-stats", get(get_graph_stats))
        .route("/api/adjacency-matrix", get(get_adjacency_matrix))
        .route("/api/save-graph", post(save_graph))
        .route("/api/export-html", post(export_html))
        .route("/api/export-html-d3", post(export_html_d3))
        .with_state(state)
        .layer(
            ServiceBuilder::new()
                .layer(CorsLayer::permissive())
                .into_inner(),
        );

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .unwrap();

    let msg = format!(
        "\t 🌐 {} {}{}",
        "Graph Explorer running on".bold().bright_cyan(),
        "http://localhost:".bold().bright_green(),
        port.to_string().bold().bright_green()
    );
    println!(" {}", msg);

    // println!("\t 🌐 Graph Explorer running on http://localhost:{}", port);

    let msg = format!("\t 📁 Open the above URL in your browser to start exploring graphs");
    println!("{}", msg.bright_yellow().bold());

    // println!("\t 📁 Open the above URL in your browser to start exploring graphs");

    axum::serve(listener, app).await.unwrap();
    Ok(())
}

// Route handlers
async fn upload_csv(
    State(state): State<SharedState>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut csv_content = String::new();
    let mut filename = "uploaded.csv".to_string();

    while let Some(field) = multipart.next_field().await.unwrap() {
        let name = field.name().unwrap_or("").to_string();

        if name == "csv" {
            if let Some(file_name) = field.file_name() {
                filename = file_name.to_string();
            }

            let data = field.bytes().await.unwrap();
            match String::from_utf8(data.to_vec()) {
                Ok(content) => csv_content = content,
                Err(_) => {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": "Invalid UTF-8 in CSV file"})),
                    )
                        .into_response();
                }
            }
            break;
        }
    }

    if csv_content.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "No CSV content received"})),
        )
            .into_response();
    }

    // Parse CSV from string
    match parse_csv_from_string(&csv_content, &filename) {
        Ok(csv_data) => {
            let column_info = csv_data.get_column_info();
            let mut app_state = state.lock().await;
            app_state.csv_data = Some(csv_data.clone());

            Json(json!({
                "filename": csv_data.filename,
                "headers": csv_data.headers,
                "records": csv_data.records,
                "column_info": column_info
            }))
            .into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": err.to_string()})),
        )
            .into_response(),
    }
}

async fn build_graph(
    State(state): State<SharedState>,
    Json(payload): Json<BuildGraphRequest>,
) -> impl IntoResponse {
    let mut app_state = state.lock().await;

    let csv_data = match app_state.csv_data.as_ref() {
        Some(data) => data,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "No CSV data loaded"})),
            )
                .into_response();
        }
    };

    match GraphBuilder::from_csv_data(
        csv_data,
        &payload.id_column,
        &payload.label_column,
        &payload.relationship_columns,
    ) {
        Ok(graph_builder) => {
            let graph_data =
                graph_builder.to_graph_data(&csv_data.filename, &payload.relationship_columns);
            app_state.graph_builder = Some(graph_builder);
            app_state.graph_data = Some(graph_data.clone());
            Json(graph_data).into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": err.to_string()})),
        )
            .into_response(),
    }
}

async fn find_shortest_path(
    State(state): State<SharedState>,
    Json(payload): Json<PathRequest>,
) -> impl IntoResponse {
    let app_state = state.lock().await;

    let graph_builder = match app_state.graph_builder.as_ref() {
        Some(builder) => builder,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "No graph built yet"})),
            )
                .into_response();
        }
    };

    match GraphAnalyzer::shortest_path(graph_builder, &payload.source_id, &payload.target_id) {
        Ok(path_result) => Json(path_result).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": err.to_string()})),
        )
            .into_response(),
    }
}

async fn get_graph_stats(State(state): State<SharedState>) -> impl IntoResponse {
    let app_state = state.lock().await;

    let graph_builder = match app_state.graph_builder.as_ref() {
        Some(builder) => builder,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "No graph built yet"})),
            )
                .into_response();
        }
    };

    let stats = GraphAnalyzer::graph_statistics(graph_builder);
    Json(stats).into_response()
}

async fn get_adjacency_matrix(State(state): State<SharedState>) -> impl IntoResponse {
    let app_state = state.lock().await;

    let graph_builder = match app_state.graph_builder.as_ref() {
        Some(builder) => builder,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "No graph built yet"})),
            )
                .into_response();
        }
    };

    match GraphAnalyzer::adjacency_matrix(graph_builder) {
        Ok(matrix) => Json(matrix).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": err.to_string()})),
        )
            .into_response(),
    }
}

async fn save_graph(
    State(state): State<SharedState>,
    Json(payload): Json<SaveRequest>,
) -> impl IntoResponse {
    let app_state = state.lock().await;

    let graph_data = match app_state.graph_data.as_ref() {
        Some(data) => data,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": "No graph data to save"})),
            )
                .into_response();
        }
    };

    let filename = format!(
        "{}_{}.{}",
        payload.filename.unwrap_or_else(|| "graph".to_string()),
        chrono::Utc::now().format("%Y%m%d_%H%M%S"),
        match payload.format.as_str() {
            "graphml" => "graphml",
            "csv" => "csv",
            _ => "json",
        }
    );

    let filepath = PathBuf::from("exports").join(&filename);

    if let Err(err) = std::fs::create_dir_all("exports") {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": format!("Failed to create exports directory: {}", err)})),
        )
            .into_response();
    }

    let result = match payload.format.as_str() {
        "graphml" => GraphDatabase::save_as_graphml(graph_data, &filepath),
        "csv" => GraphDatabase::save_as_csv(graph_data, &filepath),
        _ => GraphDatabase::save_as_json(graph_data, &filepath),
    };

    match result {
        Ok(()) => Json(json!({
            "filename": filename,
            "path": filepath.display().to_string()
        }))
        .into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": err.to_string()})),
        )
            .into_response(),
    }
}

// Request/Response types
#[derive(serde::Deserialize)]
struct BuildGraphRequest {
    id_column: String,
    label_column: String,
    relationship_columns: Vec<String>,
}

#[derive(serde::Deserialize)]
struct PathRequest {
    source_id: String,
    target_id: String,
}

#[derive(serde::Deserialize)]
struct SaveRequest {
    format: String,
    filename: Option<String>,
}

// Helper functions
fn parse_csv_from_string(content: &str, filename: &str) -> crate::errors::Result<CsvData> {
    let mut reader = csv::Reader::from_reader(content.as_bytes());
    let headers = reader.headers()?.clone();
    let headers: Vec<String> = headers.iter().map(|h| h.to_string()).collect();

    let mut records = Vec::new();
    for result in reader.records() {
        let record = result?;
        let mut row = HashMap::new();

        for (i, field) in record.iter().enumerate() {
            if let Some(header) = headers.get(i) {
                row.insert(header.clone(), field.to_string());
            }
        }
        records.push(row);
    }

    Ok(CsvData {
        headers,
        records,
        filename: filename.to_string(),
    })
}

async fn export_html(Json(graph_data): Json<serde_json::Value>) -> impl IntoResponse {
    // Generate standalone HTML with embedded graph data using Vis.js
    let html_content = generate_standalone_html(&graph_data);

    (
        StatusCode::OK,
        [
            ("Content-Type", "text/html"),
            ("Content-Disposition", "attachment; filename=graph_vis.html"),
        ],
        html_content,
    )
}

async fn export_html_d3(Json(graph_data): Json<serde_json::Value>) -> impl IntoResponse {
    // Generate standalone HTML with embedded graph data using D3.js (legacy)
    let html_content = generate_standalone_html_d3(&graph_data);

    (
        StatusCode::OK,
        [
            ("Content-Type", "text/html"),
            ("Content-Disposition", "attachment; filename=graph_d3.html"),
        ],
        html_content,
    )
}

fn generate_standalone_html(graph_data: &serde_json::Value) -> String {
    // Transform the graph data to D3.js format
    let mut d3_data = graph_data.clone();

    // If edges array exists, rename it to links for D3.js compatibility
    if let Some(edges) = graph_data.get("edges") {
        if let Some(obj) = d3_data.as_object_mut() {
            obj.insert("links".to_string(), edges.clone());
            // Keep the edges array for backward compatibility, but add links
        }
    }

    let data_json = serde_json::to_string_pretty(&d3_data).unwrap_or_else(|_| "{}".to_string());

    // Read the working D3.js template file content and inject the data
    let html_template = include_str!("../templates/vis_working.html");
    html_template.replace("{{GRAPH_DATA}}", &data_json)
}

fn generate_standalone_html_d3(graph_data: &serde_json::Value) -> String {
    let data_json = serde_json::to_string_pretty(graph_data).unwrap_or_else(|_| "{}".to_string());

    // Read the D3.js template file content and inject the data
    let html_template = include_str!("../templates/standalone.html");
    html_template.replace("{{GRAPH_DATA}}", &data_json)
}
