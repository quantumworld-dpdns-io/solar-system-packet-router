CREATE TABLE IF NOT EXISTS packets (
    id VARCHAR PRIMARY KEY,
    source_node VARCHAR NOT NULL,
    destination_node VARCHAR NOT NULL,
    payload BYTES,
    priority VARCHAR DEFAULT 'normal',
    status VARCHAR DEFAULT 'queued',
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    delivered_at TIMESTAMP,
    ttl_seconds INTEGER DEFAULT 86400,
    hop_count INTEGER DEFAULT 0,
    max_hops INTEGER DEFAULT 16,
    metadata JSON
);

CREATE INDEX idx_packets_source ON packets(source_node);
CREATE INDEX idx_packets_destination ON packets(destination_node);
CREATE INDEX idx_packets_status ON packets(status);
CREATE INDEX idx_packets_created ON packets(created_at);
