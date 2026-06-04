CREATE TABLE IF NOT EXISTS contacts (
    id VARCHAR PRIMARY KEY,
    source_node VARCHAR NOT NULL,
    destination_node VARCHAR NOT NULL,
    start_time TIMESTAMP NOT NULL,
    end_time TIMESTAMP NOT NULL,
    data_rate_bps BIGINT,
    reliability DOUBLE,
    link_type VARCHAR,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_contacts_source ON contacts(source_node);
CREATE INDEX idx_contacts_destination ON contacts(destination_node);
CREATE INDEX idx_contacts_time ON contacts(start_time, end_time);
