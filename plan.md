# Solar System Packet Router — Implementation Plan

> DTN-based store-and-forward packet routing SaaS for deep-space missions.

## Architecture Summary

Microservices architecture with **OpenResty (Nginx + Lua)** API gateway, polyglot services connected via a **service mesh**, exposing **REST + gRPC** APIs, with full observability, post-quantum security, and federated ML route optimization.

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
                       │  REST proxy · gRPC pass │
                       │  OTel trace injection  │
                       └───────────┬───────────┘
                                   │
         ┌─────────────────────────┼─────────────────────────┐
         │                         │                         │
┌────────▼────────┐  ┌─────────────▼──────────┐  ┌──────────▼──────────┐
│ router (Rust)   │  │ packet-store (Rust)    │  │ auth (Go)           │
│ Arrow+DataFusion│  │ Iceberg + Polaris      │  │ PQC (liboqs) + JWT  │
│ Route compute   │  │ Durable storage        │  │ Token issuance      │
└────────┬────────┘  └─────────────┬──────────┘  └──────────┬──────────┘
         │                         │                         │
┌────────▼────────┐  ┌─────────────▼──────────┐  ┌──────────▼──────────┐
│ cache (Rust)    │  │ vector-index (Python)  │  │ analytics (Python)  │
│ DragonflyDB     │  │ Qdrant                 │  │ DuckDB              │
│ Hot route cache │  │ Route similarity       │  │ Network stats       │
└─────────────────┘  └────────────────────────┘  └─────────────────────┘

         ┌─────────────────────────────────────────────┐
         │ federated-learner (Python)                  │
         │ Flower + NVIDIA FLARE                       │
         │ Privacy-preserving route ML                 │
         └─────────────────────────────────────────────┘

         ┌─────────────────────────────────────────────┐
         │ OBSERVABILITY                               │
         │ OpenTelemetry → Arize Phoenix / W&B Weave   │
         │ LangSmith · Grafana dashboards              │
         └─────────────────────────────────────────────┘

         ┌─────────────────────────────────────────────┐
         │ SECURITY                                    │
         │ Cilium Tetragon (eBPF) · WASI sandboxing   │
         │ Post-quantum key exchange                   │
         └─────────────────────────────────────────────┘
```

## Technology Stack

| Layer | Technology | Purpose |
|-------|-----------|---------|
| API Gateway | OpenResty (Nginx + Lua) | Dynamic routing, JWT, rate limiting, CORS, OTel injection |
| Core Router | Rust + Apache Arrow + DataFusion | High-performance DTN bundle routing, contact graph queries |
| Route Cache | Rust + DragonflyDB | Redis-compatible hot route + session caching |
| Packet Store | Rust + Apache Iceberg + Apache Polaris | Durable packet metadata in lakehouse format |
| Route Search | Python + Qdrant | Vector similarity search for optimal route matching |
| Analytics | Python + DuckDB + Apache DataFusion | Delivery stats, latency analysis, network health |
| Auth | Go + liboqs (PQC) + JWT | Post-quantum key exchange, token issuance |
| Federated ML | Python + Flower + NVIDIA FLARE | Privacy-preserving route optimization across ground stations |
| Observability | OpenTelemetry + Arize Phoenix + W&B Weave | Distributed tracing, ML experiment tracking |
| Security | Cilium Tetragon (eBPF) + WASI 0.3 | Runtime enforcement, sandboxed packet inspection |
| Federation | Trino + Apache Gravitino | Federated queries across distributed packet stores |
| CI/CD | GitHub Actions + Docker + Kubernetes | Automated build, test, deploy |

## Service Map

| Service | Language | HTTP Port | gRPC Port | Key Dependencies |
|---------|----------|-----------|-----------|------------------|
| nginx-gateway | OpenResty | 80, 443 | 8443 | All backend services |
| router | Rust | 8080 | 9090 | cache, dragonfly |
| cache | Rust | 8081 | — | dragonfly |
| packet-store | Rust | 8082 | 9092 | iceberg, polaris |
| vector-index | Python | 8083 | — | qdrant |
| analytics | Python | 8084 | — | duckdb |
| auth | Go | 8085 | — | liboqs |
| federated-learner | Python | 8086 | — | flower |
| dragonfly | — | 6379 | — | — |
| qdrant | — | 6333 | — | — |
| otel-collector | — | 4317 | 4318 | — |

## Nginx Routing Map

| Endpoint Pattern | Backend | Protocol |
|-----------------|---------|----------|
| `GET/POST /api/v1/routes/*` | router:8080 | HTTP |
| `GET/PUT/DELETE /api/v1/packets/*` | packet-store:8082 | HTTP |
| `GET /api/v1/analytics/*` | analytics:8084 | HTTP |
| `POST /api/v1/auth/*` | auth:8085 | HTTP |
| `POST /api/v1/vector/search` | vector-index:8083 | HTTP |
| `grpc dtn.Router/*` | router:9090 | gRPC |
| `grpc dtn.PacketStore/*` | packet-store:9092 | gRPC |
| `POST /api/v1/ml/*` | federated-learner:8086 | HTTP |
| `/health` | nginx local | HTTP |

## Lua Request Flow (OpenResty)

```
Client → ssl.conf (TLS termination)
       → cors.lua (CORS headers)
       → auth.lua (JWT + PQC validation)
       → rate_limit.lua (per-tenant limits via Dragonfly)
       → tracing.lua (inject OTel trace-id/span-id)
       → routes.lua (match path → handler)
       → handler.lua (proxy_pass / grpc_pass)
       → Response headers + metrics logging
```

## Implementation Phases

### Phase 1: Foundation
- [x] Write plan.md
- [ ] Create full directory structure
- [ ] OpenResty gateway (nginx.conf, Lua handlers, Dockerfile)
- [ ] Shared protobuf definitions (proto/)
- [ ] Router service scaffold (Rust + Arrow + DataFusion)
- [ ] Cache service scaffold (Rust + Dragonfly)
- [ ] Docker Compose (local dev)
- [ ] CI pipeline (GitHub Actions multi-service)
- [ ] Architecture docs + ADRs

### Phase 2: Storage
- [ ] Packet-store service (Rust + Iceberg + Polaris)
- [ ] Iceberg catalog integration
- [ ] Packet lifecycle management

### Phase 3: Intelligence
- [ ] Vector-index service (Python + Qdrant)
- [ ] Analytics service (Python + DuckDB)
- [ ] Route similarity search
- [ ] Network analytics queries

### Phase 4: Observability
- [ ] OpenTelemetry collector config
- [ ] Arize Phoenix integration
- [ ] Weights & Biases Weave tracking
- [ ] LangSmith trace hooks
- [ ] Grafana dashboard definitions

### Phase 5: Security
- [ ] Auth service (Go + PQC/liboqs + JWT)
- [ ] Cilium Tetragon eBPF network policies
- [ ] WASI sandboxing for packet inspection
- [ ] PQC key exchange for deep-space comms

### Phase 6: Federated ML
- [ ] Federated learner service (Python + Flower)
- [ ] NVIDIA FLARE integration
- [ ] Route prediction model training

### Phase 7: Federation
- [ ] Trino federated query engine
- [ ] Apache Gravitino metadata governance
- [ ] Cross-station catalog integration

## Directory Structure

```
solar-system-packet-router/
├── plan.md
├── services/
│   ├── router/               # Rust — DTN routing engine
│   │   ├── src/
│   │   ├── Cargo.toml
│   │   └── Dockerfile
│   ├── cache/                # Rust — Dragonfly cache
│   │   ├── src/
│   │   ├── Cargo.toml
│   │   └── Dockerfile
│   ├── packet-store/         # Rust — Iceberg storage
│   │   ├── src/
│   │   ├── Cargo.toml
│   │   └── Dockerfile
│   ├── vector-index/         # Python — Qdrant
│   │   ├── src/
│   │   ├── pyproject.toml
│   │   └── Dockerfile
│   ├── analytics/            # Python — DuckDB
│   │   ├── src/
│   │   ├── pyproject.toml
│   │   └── Dockerfile
│   ├── auth/                 # Go — PQC auth
│   │   ├── cmd/
│   │   ├── internal/
│   │   ├── go.mod
│   │   └── Dockerfile
│   └── federated-learner/    # Python — Flower
│       ├── src/
│       ├── pyproject.toml
│       └── Dockerfile
├── proto/                    # Shared protobuf definitions
│   ├── packet.proto
│   ├── route.proto
│   ├── analytics.proto
│   └── gateway.proto
├── deploy/
│   ├── nginx/                # OpenResty gateway
│   │   ├── nginx.conf
│   │   ├── conf.d/
│   │   ├── lua/
│   │   └── Dockerfile
│   ├── docker-compose.yml
│   ├── k8s/
│   └── cilium/
├── observability/
│   ├── otel-collector.yml
│   ├── dashboards/
│   └── alerts/
├── docs/
│   ├── architecture/
│   │   └── ADR-001-openresty-gateway.md
│   ├── api/
│   ├── runbooks/
│   └── CONTRIBUTING.md
├── tests/
│   ├── unit/
│   ├── integration/
│   └── e2e/
├── .github/
│   └── workflows/
│       ├── ci.yml
│       ├── release.yml
│       └── security.yml
├── .gitignore
├── .env.example
├── README.md
└── LICENSE
```
