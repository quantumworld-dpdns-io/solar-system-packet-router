use std::net::SocketAddr;
use axum::{routing::get, Router, Json, extract::State};
use fred::prelude::*;
use serde_json::{json, Value};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
struct CacheState {
    client: RedisClient,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "dtn_cache=debug".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let dragonfly_url = std::env::var("DRAGONFLY_URL")
        .unwrap_or_else(|_| "redis://dragonfly:6379".into());

    let config = RedisConfig::from_url(&dragonfly_url)?;
    let client = RedisClient::new(config, None, None, None);
    client.init().await?;

    tracing::info!("Connected to Dragonfly at {}", dragonfly_url);

    let state = CacheState { client };

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/v1/cache/:key", get(cache_get).put(cache_set).delete(cache_delete))
        .with_state(state);

    let addr: SocketAddr = "0.0.0.0:8081".parse()?;
    tracing::info!("Cache service listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "healthy",
        "service": "dtn-cache",
    }))
}

async fn cache_get(
    State(state): State<CacheState>,
    axum::extract::Path(key): axum::extract::Path<String>,
) -> Result<Json<Value>, axum::http::StatusCode> {
    let result: Option<String> = state.client.get(&key).await
        .map_err(|_| axum::http::StatusCode::INTERNAL_SERVER_ERROR)?;

    match result {
        Some(val) => Ok(Json(json!({"key": key, "value": val}))),
        None => Err(axum::http::StatusCode::NOT_FOUND),
    }
}

#[derive(serde::Deserialize)]
struct CacheSetRequest {
    value: String,
    ttl_secs: Option<u64>,
}

async fn cache_set(
    State(state): State<CacheState>,
    axum::extract::Path(key): axum::extract::Path<String>,
    Json(payload): Json<CacheSetRequest>,
) -> Result<Json<Value>, axum::http::StatusCode> {
    match payload.ttl_secs {
        Some(ttl) => {
            state.client.setex(&key, ttl, &payload.value).await
                .map_err(|_| axum::http::StatusCode::INTERNAL_SERVER_ERROR)?;
        }
        None => {
            state.client.set(&key, &payload.value).await
                .map_err(|_| axum::http::StatusCode::INTERNAL_SERVER_ERROR)?;
        }
    }

    Ok(Json(json!({"key": key, "stored": true})))
}

async fn cache_delete(
    State(state): State<CacheState>,
    axum::extract::Path(key): axum::extract::Path<String>,
) -> Result<Json<Value>, axum::http::StatusCode> {
    state.client.del(&key).await
        .map_err(|_| axum::http::StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({"key": key, "deleted": true})))
}
