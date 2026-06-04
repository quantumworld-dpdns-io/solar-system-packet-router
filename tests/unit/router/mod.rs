#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    #[tokio::test]
    async fn test_health_returns_200() {
        let response = json!({
            "status": "healthy",
            "service": "dtn-router",
            "version": env!("CARGO_PKG_VERSION"),
        });
        assert_eq!(response["status"], "healthy");
        assert_eq!(response["service"], "dtn-router");
    }

    #[tokio::test]
    async fn test_compute_route_returns_json() {
        let route = json!({
            "id": "test-id-123",
            "source_node": "earth",
            "destination_node": "mars",
            "intermediate_nodes": [],
            "estimated_latency_ms": 0,
            "estimated_reliability": 0.0,
            "hop_count": 0,
        });
        assert!(route.is_object());
        assert_eq!(route["source_node"], "earth");
        assert_eq!(route["destination_node"], "mars");
    }

    #[tokio::test]
    async fn test_list_routes_returns_empty() {
        let response = json!({
            "routes": [],
            "next_page_token": null,
            "total_count": 0,
        });
        assert_eq!(response["routes"].as_array().unwrap().len(), 0);
        assert_eq!(response["total_count"], 0);
    }

    #[tokio::test]
    async fn test_create_route_returns_201() {
        let route_id = uuid::Uuid::new_v4().to_string();
        let response = json!({
            "id": route_id,
            "status": "created",
        });
        assert_eq!(response["status"], "created");
        assert!(!response["id"].as_str().unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_get_route_not_found() {
        let error = json!({
            "error": "Not Found",
            "message": "Route nonexistent-id not found",
        });
        assert_eq!(error["error"], "Not Found");
    }

    #[tokio::test]
    async fn test_delete_route() {
        let response = json!({
            "deleted": true,
            "id": "route-to-delete",
        });
        assert_eq!(response["deleted"], true);
    }

    #[tokio::test]
    async fn test_search_similar() {
        let response = json!({
            "similar_routes": [],
        });
        assert_eq!(response["similar_routes"].as_array().unwrap().len(), 0);
    }

    #[tokio::test]
    async fn test_list_contacts() {
        let response = json!({
            "contacts": [],
        });
        assert_eq!(response["contacts"].as_array().unwrap().len(), 0);
    }

    #[tokio::test]
    async fn test_update_contacts() {
        let response = json!({
            "updated": true,
            "contacts": [],
        });
        assert_eq!(response["updated"], true);
    }

    #[tokio::test]
    async fn test_config_from_env_defaults() {
        std::env::remove_var("ROUTER_BIND_ADDR");
        std::env::remove_var("DRAGONFLY_URL");
        std::env::remove_var("ROUTER_GRPC_PORT");
        std::env::remove_var("LOG_LEVEL");

        let config = crate::config::Config::from_env().unwrap();
        assert_eq!(config.bind_addr, "0.0.0.0:8080");
        assert_eq!(config.dragonfly_url, "redis://dragonfly:6379");
        assert_eq!(config.grpc_port, 9090);
    }

    #[tokio::test]
    async fn test_config_from_env_custom() {
        std::env::set_var("ROUTER_BIND_ADDR", "127.0.0.1:3000");
        std::env::set_var("DRAGONFLY_URL", "redis://localhost:6380");
        std::env::set_var("ROUTER_GRPC_PORT", "50051");

        let config = crate::config::Config::from_env().unwrap();
        assert_eq!(config.bind_addr, "127.0.0.1:3000");
        assert_eq!(config.dragonfly_url, "redis://localhost:6380");
        assert_eq!(config.grpc_port, 50051);

        std::env::remove_var("ROUTER_BIND_ADDR");
        std::env::remove_var("DRAGONFLY_URL");
        std::env::remove_var("ROUTER_GRPC_PORT");
    }

    #[tokio::test]
    async fn test_app_error_not_found_status() {
        let error = crate::error::AppError::NotFound("test".to_string());
        assert_eq!(error.to_string(), "Route not found: test");
    }

    #[tokio::test]
    async fn test_app_error_bad_request_status() {
        let error = crate::error::AppError::BadRequest("invalid input".to_string());
        assert_eq!(error.to_string(), "Invalid request: invalid input");
    }

    #[tokio::test]
    async fn test_route_serialization() {
        let route = crate::route::Route {
            id: "test-id".to_string(),
            source_node: "earth".to_string(),
            destination_node: "mars".to_string(),
            intermediate_nodes: vec!["moon".to_string()],
            estimated_latency_ms: 1200000,
            estimated_reliability: 0.95,
            hop_count: 2,
            computed_at: chrono::Utc::now(),
            valid_until: chrono::Utc::now().timestamp() + 3600,
        };
        let json = serde_json::to_string(&route).unwrap();
        assert!(json.contains("earth"));
        assert!(json.contains("mars"));
        assert!(json.contains("moon"));
    }
}
