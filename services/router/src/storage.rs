use fred::prelude::*;
use serde::{de::DeserializeOwned, Serialize};

#[derive(Debug, Clone)]
pub struct DragonflyStore {
    client: RedisClient,
}

impl DragonflyStore {
    pub async fn new(url: &str) -> anyhow::Result<Self> {
        let config = RedisConfig::from_url(url)?;
        let client = RedisClient::new(config, None, None, None);

        // Test connection
        let _ = client.init().await?;

        tracing::info!("Connected to Dragonfly at {}", url);

        Ok(Self { client })
    }

    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> anyhow::Result<Option<T>> {
        let result: Option<String> = self.client.get(key).await?;
        match result {
            Some(json_str) => {
                let value: T = serde_json::from_str(&json_str)?;
                Ok(Some(value))
            }
            None => Ok(None),
        }
    }

    pub async fn set<T: Serialize>(&self, key: &str, value: &T, ttl_secs: Option<u64>) -> anyhow::Result<()> {
        let json_str = serde_json::to_string(value)?;
        match ttl_secs {
            Some(ttl) => {
                self.client.setex(key, ttl, json_str).await?;
            }
            None => {
                self.client.set(key, json_str).await?;
            }
        }
        Ok(())
    }

    pub async fn delete(&self, key: &str) -> anyhow::Result<()> {
        self.client.del(key).await?;
        Ok(())
    }

    pub async fn exists(&self, key: &str) -> anyhow::Result<bool> {
        let count: i64 = self.client.exists(key).await?;
        Ok(count > 0)
    }

    pub async fn incr(&self, key: &str) -> anyhow::Result<i64> {
        let result: i64 = self.client.incr(key).await?;
        Ok(result)
    }
}
