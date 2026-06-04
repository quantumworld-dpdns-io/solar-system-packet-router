use std::net::SocketAddr;
use axum::{routing::get, Router};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod error;
mod handler;
mod route;
mod storage;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "dtn_router=debug,tower_http=debug".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = config::Config::from_env()?;
    tracing::info!("Starting DTN Router service on {}", config.bind_addr);

    let dragonfly = storage::DragonflyStore::new(&config.dragonfly_url).await?;

    let route_service = route::RouteService::new(dragonfly).await?;

    let app = Router::new()
        .route("/health", get(handler::health))
        .route("/api/v1/routes/compute", get(handler::compute_route))
        .route("/api/v1/routes", get(handler::list_routes).post(handler::create_route))
        .route("/api/v1/routes/:id", get(handler::get_route).delete(handler::delete_route))
        .route("/api/v1/routes/:id/similar", get(handler::search_similar))
        .route("/api/v1/contacts", get(handler::list_contacts).post(handler::update_contacts))
        .with_state(route_service)
        .layer(
            tower_http::trace::TraceLayer::new_for_http()
                .make_span_with(tower_http::trace::DefaultMakeSpan::new().include_headers(true))
        );

    let addr: SocketAddr = config.bind_addr.parse()?;
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
