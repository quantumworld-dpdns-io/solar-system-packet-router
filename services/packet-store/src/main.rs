use std::net::SocketAddr;
use axum::{routing::{get, post}, Router, Json, extract::{State, Path}, http::StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;
use chrono::Utc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Packet {
    pub id: String,
    pub source_node: String,
    pub destination_node: String,
    pub payload: String,
    pub priority: String,
    pub status: String,
    pub created_at: String,
    pub expires_at: Option<String>,
    pub ttl_seconds: i64,
    pub metadata: std::collections::HashMap<String, String>,
    pub hop_count: i32,
    pub max_hops: i32,
}

#[derive(Clone)]
struct StoreState {
    packets: std::sync::Arc<tokio::sync::RwLock<std::collections::HashMap<String, Packet>>>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "dtn_packet_store=debug".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting Packet Store service");

    let state = StoreState {
        packets: std::sync::Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/v1/packets", get(list_packets).post(create_packet))
        .route("/api/v1/packets/:id", get(get_packet).put(update_packet).delete(delete_packet))
        .with_state(state);

    let addr: SocketAddr = "0.0.0.0:8082".parse()?;
    tracing::info!("Packet Store listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "healthy",
        "service": "dtn-packet-store",
    }))
}

#[derive(Deserialize)]
struct CreatePacketRequest {
    source_node: String,
    destination_node: String,
    payload: String,
    priority: Option<String>,
    ttl_seconds: Option<i64>,
    metadata: Option<std::collections::HashMap<String, String>>,
}

async fn create_packet(
    State(state): State<StoreState>,
    Json(req): Json<CreatePacketRequest>,
) -> Result<(StatusCode, Json<Value>), StatusCode> {
    let packet = Packet {
        id: Uuid::new_v4().to_string(),
        source_node: req.source_node,
        destination_node: req.destination_node,
        payload: req.payload,
        priority: req.priority.unwrap_or_else(|| "normal".into()),
        status: "queued".into(),
        created_at: Utc::to_rfc3339(&Utc::now()),
        expires_at: None,
        ttl_seconds: req.ttl_seconds.unwrap_or(86400),
        metadata: req.metadata.unwrap_or_default(),
        hop_count: 0,
        max_hops: 16,
    };

    let id = packet.id.clone();
    state.packets.write().await.insert(id.clone(), packet.clone());

    tracing::info!("Created packet: {}", id);

    Ok((StatusCode::CREATED, Json(json!(packet))))
}

async fn list_packets(
    State(state): State<StoreState>,
) -> Result<Json<Value>, StatusCode> {
    let packets: Vec<&Packet> = state.packets.read().await.values().collect();
    Ok(Json(json!({
        "packets": packets,
        "total_count": packets.len(),
    })))
}

async fn get_packet(
    State(state): State<StoreState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    let packets = state.packets.read().await;
    match packets.get(&id) {
        Some(packet) => Ok(Json(json!(packet))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

#[derive(Deserialize)]
struct UpdatePacketRequest {
    status: Option<String>,
    metadata: Option<std::collections::HashMap<String, String>>,
}

async fn update_packet(
    State(state): State<StoreState>,
    Path(id): Path<String>,
    Json(req): Json<UpdatePacketRequest>,
) -> Result<Json<Value>, StatusCode> {
    let mut packets = state.packets.write().await;
    match packets.get_mut(&id) {
        Some(packet) => {
            if let Some(status) = req.status {
                packet.status = status;
            }
            if let Some(metadata) = req.metadata {
                packet.metadata.extend(metadata);
            }
            Ok(Json(json!(packet)))
        }
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn delete_packet(
    State(state): State<StoreState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    let mut packets = state.packets.write().await;
    match packets.remove(&id) {
        Some(_) => Ok(Json(json!({"deleted": true, "id": id}))),
        None => Err(StatusCode::NOT_FOUND),
    }
}
