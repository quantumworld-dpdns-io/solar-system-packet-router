"""DTN Analytics Service — Network analytics using DuckDB."""

import os
from datetime import datetime, timedelta
from contextlib import asynccontextmanager

import duckdb
from fastapi import FastAPI, Query
from pydantic import BaseModel

DB_PATH = os.getenv("DUCKDB_PATH", "/data/dtn_analytics.duckdb")

con: duckdb.DuckDBPyConnection = None


@asynccontextmanager
async def lifespan(app: FastAPI):
    global con
    con = duckdb.connect(DB_PATH)

    # Create tables
    con.execute("""
        CREATE TABLE IF NOT EXISTS packets (
            id VARCHAR PRIMARY KEY,
            source_node VARCHAR,
            destination_node VARCHAR,
            priority VARCHAR,
            status VARCHAR,
            created_at TIMESTAMP,
            delivered_at TIMESTAMP,
            hop_count INTEGER,
            latency_ms DOUBLE,
            reliability DOUBLE
        )
    """)

    con.execute("""
        CREATE TABLE IF NOT EXISTS routes (
            id VARCHAR PRIMARY KEY,
            source_node VARCHAR,
            destination_node VARCHAR,
            hop_count INTEGER,
            avg_latency_ms DOUBLE,
            reliability DOUBLE,
            packets_routed INTEGER DEFAULT 0,
            computed_at TIMESTAMP
        )
    """)

    con.execute("""
        CREATE TABLE IF NOT EXISTS node_health (
            node_id VARCHAR,
            checked_at TIMESTAMP,
            status VARCHAR,
            cpu_usage DOUBLE,
            memory_usage DOUBLE,
            active_connections INTEGER,
            packets_queued INTEGER
        )
    """)

    yield
    con.close()


app = FastAPI(title="DTN Analytics", lifespan=lifespan)


class DeliveryStats(BaseModel):
    total_packets: int
    delivered_packets: int
    failed_packets: int
    expired_packets: int
    delivery_rate: float
    avg_latency_ms: float
    p95_latency_ms: float
    p99_latency_ms: float


class NodeHealth(BaseModel):
    node_id: str
    status: str
    cpu_usage: float
    memory_usage: float
    active_connections: int
    packets_queued: int


class NetworkHealth(BaseModel):
    total_nodes: int
    active_nodes: int
    degraded_nodes: int
    offline_nodes: int
    overall_health_score: float
    node_health: list[NodeHealth]


@app.get("/health")
async def health():
    return {"status": "healthy", "service": "dtn-analytics"}


@app.get("/api/v1/analytics/delivery-stats")
async def get_delivery_stats(
    start_time: str = Query(default=None, description="ISO format start time"),
    end_time: str = Query(default=None, description="ISO format end time"),
    source_node: str = Query(default=None),
    destination_node: str = Query(default=None),
) -> DeliveryStats:
    """Query delivery statistics for a time range."""
    if not start_time:
        start_time = (datetime.utcnow() - timedelta(hours=24)).isoformat()
    if not end_time:
        end_time = datetime.utcnow().isoformat()

    query = """
        SELECT
            COUNT(*) as total,
            COUNT(CASE WHEN status = 'delivered' THEN 1 END) as delivered,
            COUNT(CASE WHEN status = 'failed' THEN 1 END) as failed,
            COUNT(CASE WHEN status = 'expired' THEN 1 END) as expired,
            COALESCE(AVG(CASE WHEN status = 'delivered' THEN latency_ms END), 0) as avg_latency,
            COALESCE(PERCENTILE_CONT(0.95) WITHIN GROUP (ORDER BY CASE WHEN status = 'delivered' THEN latency_ms END), 0) as p95,
            COALESCE(PERCENTILE_CONT(0.99) WITHIN GROUP (ORDER BY CASE WHEN status = 'delivered' THEN latency_ms END), 0) as p99
        FROM packets
        WHERE created_at BETWEEN ? AND ?
    """
    params = [start_time, end_time]

    if source_node:
        query += " AND source_node = ?"
        params.append(source_node)
    if destination_node:
        query += " AND destination_node = ?"
        params.append(destination_node)

    result = con.execute(query, params).fetchone()

    total = result[0] or 0
    delivered = result[1] or 0

    return DeliveryStats(
        total_packets=total,
        delivered_packets=delivered,
        failed_packets=result[2] or 0,
        expired_packets=result[3] or 0,
        delivery_rate=delivered / total if total > 0 else 0.0,
        avg_latency_ms=result[4] or 0.0,
        p95_latency_ms=result[5] or 0.0,
        p99_latency_ms=result[6] or 0.0,
    )


@app.get("/api/v1/analytics/network-health")
async def get_network_health() -> NetworkHealth:
    """Get current network health status."""
    result = con.execute("""
        SELECT
            COUNT(DISTINCT node_id) as total,
            COUNT(DISTINCT CASE WHEN status = 'healthy' THEN node_id END) as healthy,
            COUNT(DISTINCT CASE WHEN status = 'degraded' THEN node_id END) as degraded,
            COUNT(DISTINCT CASE WHEN status = 'offline' THEN node_id END) as offline
        FROM node_health
        WHERE checked_at >= (NOW() - INTERVAL '5 minutes')
    """).fetchone()

    total = result[0] or 0
    healthy = result[1] or 0
    degraded = result[2] or 0
    offline = result[3] or 0

    score = healthy / total if total > 0 else 0.0

    nodes = con.execute("""
        SELECT node_id, status, cpu_usage, memory_usage, active_connections, packets_queued
        FROM node_health
        WHERE checked_at = (
            SELECT MAX(checked_at) FROM node_health
        )
    """).fetchall()

    return NetworkHealth(
        total_nodes=total,
        active_nodes=healthy,
        degraded_nodes=degraded,
        offline_nodes=offline,
        overall_health_score=score,
        node_health=[
            NodeHealth(
                node_id=n[0], status=n[1], cpu_usage=n[2],
                memory_usage=n[3], active_connections=n[4], packets_queued=n[5]
            )
            for n in nodes
        ],
    )


@app.get("/api/v1/analytics/route-efficiency")
async def get_route_efficiency(
    route_id: str = Query(default=None),
    source_node: str = Query(default=None),
    destination_node: str = Query(default=None),
):
    """Query route efficiency metrics."""
    query = "SELECT * FROM routes WHERE 1=1"
    params = []

    if route_id:
        query += " AND id = ?"
        params.append(route_id)
    if source_node:
        query += " AND source_node = ?"
        params.append(source_node)
    if destination_node:
        query += " AND destination_node = ?"
        params.append(destination_node)

    query += " ORDER BY packets_routed DESC LIMIT 100"

    results = con.execute(query, params).fetchall()

    return {
        "routes": [
            {
                "id": r[0],
                "source_node": r[1],
                "destination_node": r[2],
                "hop_count": r[3],
                "avg_latency_ms": r[4],
                "reliability": r[5],
                "packets_routed": r[6],
            }
            for r in results
        ]
    }
