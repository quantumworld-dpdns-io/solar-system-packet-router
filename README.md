# solar-system-packet-router

> DTN-based store-and-forward packet routing SaaS for deep-space missions

Part of the [quantumworld-dpdns-io](https://github.com/quantumworld-dpdns-io) Wild SaaS & Tech Development initiative.

## Architecture

Microservices architecture with **OpenResty (Nginx + Lua)** API gateway, polyglot services, **REST + gRPC** APIs, and full observability/security stack.

```
                    ┌──────────────────┐
                    │  External Clients │
                    │ REST / gRPC / H2  │
                    └────────┬─────────┘
                             │
                 ┌───────────▼───────────┐
                 │   OPENRESTY GATEWAY    │
                 │  SSL · Rate Limiting   │
                 │  JWT+PQC · CORS        │
                 └───────────┬───────────┘
                             │
       ┌─────────────────────┼─────────────────────┐
       │                     │                     │
┌──────▼──────┐  ┌───────────▼──────────┐  ┌──────▼──────┐
│ router(Rust)│  │ packet-store (Rust)   │  │ auth (Go)   │
│ Arrow+DF    │  │ Iceberg + Polaris     │  │ PQC + JWT   │
└──────┬──────┘  └───────────┬──────────┘  └─────────────┘
       │                     │
┌──────▼──────┐  ┌───────────▼──────────┐
│ cache(Rust) │  │ vector-index(Python)  │
│ DragonflyDB │  │ Qdrant                │
└─────────────┘  └──────────────────────┘
```

## Services

| Service | Language | Port | Description |
|---------|----------|------|-------------|
| nginx-gateway | OpenResty | 80, 443, 8443 | API gateway, rate limiting, auth |
| router | Rust | 8080, 9090 | Core DTN routing (Arrow + DataFusion) |
| cache | Rust | 8081 | DragonflyDB route cache |
| packet-store | Rust | 8082, 9092 | Iceberg-backed packet storage |
| vector-index | Python | 8083 | Qdrant route similarity search |
| analytics | Python | 8084 | DuckDB network analytics |
| auth | Go | 8085 | PQC JWT authentication |
| federated-learner | Python | 8086 | Flower federated ML |

## Quick Start

```bash
# Clone
git clone https://github.com/quantumworld-dpdns-io/solar-system-packet-router.git
cd solar-system-packet-router

# Copy environment config
cp .env.example .env

# Start all services
docker compose -f deploy/docker-compose.yml up -d

# Verify
curl http://localhost/health
```

## API Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/health` | GET | Gateway health check |
| `/api/v1/routes/compute` | GET | Compute optimal route |
| `/api/v1/routes` | GET/POST | List/create routes |
| `/api/v1/packets` | GET/POST | List/create packets |
| `/api/v1/packets/:id` | GET/PUT/DELETE | Manage packet |
| `/api/v1/analytics/delivery-stats` | GET | Delivery statistics |
| `/api/v1/analytics/network-health` | GET | Network health |
| `/api/v1/vector/search` | POST | Route similarity search |
| `/api/v1/auth/login` | POST | Authenticate |
| `/api/v1/ml/predict` | POST | Route prediction |

## gRPC Services

```protobuf
service Router {
    rpc ComputeRoute(ComputeRouteRequest) returns (ComputeRouteResponse);
    rpc GetRoutes(GetRoutesRequest) returns (GetRoutesResponse);
    rpc StreamRouteUpdates(RouteFilter) returns (stream RouteUpdate);
}

service PacketStore {
    rpc CreatePacket(CreatePacketRequest) returns (CreatePacketResponse);
    rpc GetPacket(GetPacketRequest) returns (GetPacketResponse);
    rpc ListPackets(ListPacketsRequest) returns (ListPacketsResponse);
}
```

gRPC endpoint: `localhost:8443`

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Gateway | OpenResty (Nginx + Lua) |
| Core Router | Rust + Apache Arrow + DataFusion |
| Cache | DragonflyDB (Redis-compatible) |
| Storage | Apache Iceberg + Polaris |
| Vector Search | Qdrant |
| Analytics | DuckDB |
| Auth | Go + liboqs (PQC) |
| Federated ML | Flower + PyTorch |
| Observability | OpenTelemetry + Arize Phoenix |
| Security | Cilium Tetragon (eBPF) |
| CI/CD | GitHub Actions + Docker |

## Development

```bash
# Lint Rust
cargo fmt --all -- --check && cargo clippy
cd services/router && cargo build

# Lint Python
ruff check services/vector-index/src services/analytics/src

# Lint Go
cd services/auth && golangci-lint run ./...

# Run tests
cargo test          # Rust services
pytest tests/       # Python services
go test ./...       # Go services
```

## Project Structure

```
├── services/          # Microservice source code
│   ├── router/        # Rust — DTN routing engine
│   ├── cache/         # Rust — Dragonfly cache
│   ├── packet-store/  # Rust — Iceberg storage
│   ├── vector-index/  # Python — Qdrant
│   ├── analytics/     # Python — DuckDB
│   ├── auth/          # Go — PQC auth
│   └── federated-learner/  # Python — Flower ML
├── proto/             # Shared protobuf definitions
├── deploy/            # Deployment configs
│   ├── nginx/         # OpenResty gateway
│   ├── docker-compose.yml
│   └── cilium/        # Network policies
├── observability/     # OTel, dashboards, alerts
├── docs/              # Architecture, API specs, runbooks
└── tests/             # Unit, integration, e2e tests
```

## Contributing

Please read [CONTRIBUTING.md](docs/CONTRIBUTING.md) before opening a pull request.

## License

[MIT](LICENSE)
