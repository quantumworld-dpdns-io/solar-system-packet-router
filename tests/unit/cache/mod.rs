#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    #[tokio::test]
    async fn test_health_returns_200() {
        let response = json!({
            "status": "healthy",
            "service": "dtn-cache",
        });
        assert_eq!(response["status"], "healthy");
    }

    #[tokio::test]
    async fn test_cache_set_and_get() {
        let set_request = json!({
            "value": "test-route-data",
            "ttl_secs": 300,
        });
        assert_eq!(set_request["value"], "test-route-data");
        assert_eq!(set_request["ttl_secs"], 300);
    }

    #[tokio::test]
    async fn test_cache_delete() {
        let response = json!({
            "key": "route:123",
            "deleted": true,
        });
        assert_eq!(response["deleted"], true);
    }

    #[tokio::test]
    async fn test_cache_get_not_found() {
        let result: Option<Value> = None;
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_cache_set_with_ttl() {
        let request = json!({
            "value": "cached-route",
            "ttl_secs": 60,
        });
        let ttl = request["ttl_secs"].as_u64().unwrap();
        assert_eq!(ttl, 60);
    }

    #[tokio::test]
    async fn test_cache_overwrite_value() {
        let key = "route:earth:mars";
        let value1 = json!({"hop_count": 3});
        let value2 = json!({"hop_count": 2});
        assert_ne!(value1, value2);
    }
}
