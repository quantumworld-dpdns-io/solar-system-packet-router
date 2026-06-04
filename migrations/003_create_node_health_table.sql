CREATE TABLE IF NOT EXISTS node_health (
    node_id VARCHAR NOT NULL,
    checked_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    status VARCHAR NOT NULL,
    cpu_usage DOUBLE,
    memory_usage DOUBLE,
    active_connections INTEGER,
    packets_queued INTEGER
);

CREATE INDEX idx_node_health_node ON node_health(node_id);
CREATE INDEX idx_node_health_checked ON node_health(checked_at);
