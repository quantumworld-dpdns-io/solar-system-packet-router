CREATE TABLE IF NOT EXISTS routes (
    id VARCHAR PRIMARY KEY,
    source_node VARCHAR NOT NULL,
    destination_node VARCHAR NOT NULL,
    intermediate_nodes JSON,
    estimated_latency_ms INTEGER,
    estimated_reliability DOUBLE,
    hop_count INTEGER,
    computed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    valid_until TIMESTAMP,
    packets_routed INTEGER DEFAULT 0
);

CREATE INDEX idx_routes_source ON routes(source_node);
CREATE INDEX idx_routes_destination ON routes(destination_node);
CREATE INDEX idx_routes_computed ON routes(computed_at);
