-- Performance indexes for common query patterns
CREATE INDEX IF NOT EXISTS idx_packets_route_lookup ON packets(source_node, destination_node, status);
CREATE INDEX IF NOT EXISTS idx_packets_ttl ON packets(created_at, ttl_seconds);
CREATE INDEX IF NOT EXISTS idx_routes_lookup ON routes(source_node, destination_node, estimated_reliability DESC);
CREATE INDEX IF NOT EXISTS idx_contacts_active ON contacts(start_time, end_time) WHERE end_time > NOW();
CREATE INDEX IF NOT EXISTS idx_audit_log_time_range ON audit_log(created_at, action);
