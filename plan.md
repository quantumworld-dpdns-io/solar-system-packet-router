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

## Implementation Phases (247 Sub-Atomic Tasks)

Total: 247 individual tasks across 7 phases, 57 source files, 12 services.
Each task = 1 commit.

### Phase 1: Plan & Architecture (6 tasks)
- [x] plan.md: Write architecture overview section
- [x] plan.md: Write technology stack table
- [x] plan.md: Write service map and routing table
- [x] plan.md: Write Lua request flow diagram
- [x] plan.md: Write all 7 phases with checkboxes
- [x] plan.md: Write directory structure tree

### Phase 2: OpenResty Gateway (56 tasks)
- [x] deploy/nginx: Create directory tree (conf.d, lua/middleware, lua/handlers, lua/utils, lua/conf)
- [x] deploy/nginx/nginx.conf: Write worker_processes and events block
- [x] deploy/nginx/nginx.conf: Write http block with gzip, log_format, keepalive
- [x] deploy/nginx/nginx.conf: Write lua_shared_dict declarations (rate_limit, route_cache, health_checks)
- [x] deploy/nginx/nginx.conf: Write lua_package_path and init_worker_by_lua_block
- [x] deploy/nginx/nginx.conf: Write include conf.d directive
- [x] deploy/nginx/conf.d/upstreams.conf: Define upstream router_svc with least_conn + keepalive
- [x] deploy/nginx/conf.d/upstreams.conf: Define upstream router_grpc with keepalive
- [x] deploy/nginx/conf.d/upstreams.conf: Define upstream packet_store_svc
- [x] deploy/nginx/conf.d/upstreams.conf: Define upstream packet_store_grpc
- [x] deploy/nginx/conf.d/upstreams.conf: Define upstream analytics_svc
- [x] deploy/nginx/conf.d/upstreams.conf: Define upstream auth_svc
- [x] deploy/nginx/conf.d/upstreams.conf: Define upstream vector_index_svc
- [x] deploy/nginx/conf.d/upstreams.conf: Define upstream federated_learner_svc
- [x] deploy/nginx/conf.d/ssl.conf: Write SSL server block with listen 443 ssl http2
- [x] deploy/nginx/conf.d/ssl.conf: Write ssl_certificate and ssl_certificate_key directives
- [x] deploy/nginx/conf.d/ssl.conf: Write ssl_protocols, ssl_ciphers, ssl_session_cache
- [x] deploy/nginx/conf.d/ssl.conf: Write ssl_stapling and ssl_stapling_verify
- [x] deploy/nginx/conf.d/ssl.conf: Write security headers (X-Frame-Options, HSTS, etc.)
- [x] deploy/nginx/conf.d/ssl.conf: Write include routes.conf directive
- [x] deploy/nginx/conf.d/grpc.conf: Write HTTP server block on port 80 with redirect comment
- [x] deploy/nginx/conf.d/grpc.conf: Write gRPC server block on port 8443 http2
- [x] deploy/nginx/conf.d/grpc.conf: Write location /dtn.Router/ with grpc_pass
- [x] deploy/nginx/conf.d/grpc.conf: Write location /dtn.PacketStore/ with grpc_pass
- [x] deploy/nginx/conf.d/grpc.conf: Write default gRPC health check location
- [x] deploy/nginx/conf.d/routes.conf: Write /health endpoint (no auth, return 200)
- [x] deploy/nginx/conf.d/routes.conf: Write /api/v1/auth/ location with tracing
- [x] deploy/nginx/conf.d/routes.conf: Write /api/v1/routes/ location with auth+rate_limit+tracing
- [x] deploy/nginx/conf.d/routes.conf: Write /api/v1/packets/ location with 50m client_max_body_size
- [x] deploy/nginx/conf.d/routes.conf: Write /api/v1/analytics/ location
- [x] deploy/nginx/conf.d/routes.conf: Write /api/v1/vector/ location
- [x] deploy/nginx/conf.d/routes.conf: Write /api/v1/ml/ location with 120s read timeout
- [x] deploy/nginx/conf.d/routes.conf: Write CORS preflight OPTIONS handler
- [x] deploy/nginx/lua/init.lua: Write worker initialization (rate_limit flush, health_checks flush)
- [x] deploy/nginx/lua/conf/routes.lua: Write routes table mapping paths to upstreams
- [x] deploy/nginx/lua/conf/routes.lua: Write rate_limits tiers (default, premium, enterprise)
- [x] deploy/nginx/lua/conf/routes.lua: Write match() function for path routing
- [x] deploy/nginx/lua/conf/routes.lua: Write get_rate_limit() function
- [x] deploy/nginx/lua/middleware/auth.lua: Write SKIP_AUTH_PATHS list
- [x] deploy/nginx/lua/middleware/auth.lua: Write should_skip_auth() function
- [x] deploy/nginx/lua/middleware/auth.lua: Write extract_token() Bearer parser
- [x] deploy/nginx/lua/middleware/auth.lua: Write validate_jwt() verification
- [x] deploy/nginx/lua/middleware/auth.lua: Write run() main handler with claims injection
- [x] deploy/nginx/lua/middleware/rate_limit.lua: Write get_client_key() tenant/IP key builder
- [x] deploy/nginx/lua/middleware/rate_limit.lua: Write check_rate_limit() sliding window
- [x] deploy/nginx/lua/middleware/rate_limit.lua: Write run() with 429 response and headers
- [x] deploy/nginx/lua/middleware/tracing.lua: Write generate_trace_id() (32 hex chars)
- [x] deploy/nginx/lua/middleware/tracing.lua: Write generate_span_id() (16 hex chars)
- [x] deploy/nginx/lua/middleware/tracing.lua: Write run() with W3C traceparent parsing
- [x] deploy/nginx/lua/middleware/cors.lua: Write ALLOWED_ORIGINS table
- [x] deploy/nginx/lua/middleware/cors.lua: Write run() with preflight and origin validation
- [x] deploy/nginx/lua/utils/http_client.lua: Write subrequest() wrapper
- [x] deploy/nginx/Dockerfile: Write FROM openresty/openresty:alpine
- [x] deploy/nginx/Dockerfile: Write apk install, mkdir, COPY configs
- [x] deploy/nginx/Dockerfile: Write self-signed cert generation RUN
- [x] deploy/nginx/Dockerfile: Write EXPOSE, HEALTHCHECK, CMD

### Phase 3: Protobuf Definitions (27 tasks)
- [x] proto/packet.proto: Write syntax, package, option directives
- [x] proto/packet.proto: Write Priority enum (LOW, NORMAL, HIGH, CRITICAL)
- [x] proto/packet.proto: Write DeliveryStatus enum (QUEUED, IN_TRANSIT, DELIVERED, FAILED, EXPIRED)
- [x] proto/packet.proto: Write Packet message (11 fields)
- [x] proto/packet.proto: Write CreatePacketRequest and CreatePacketResponse
- [x] proto/packet.proto: Write GetPacketRequest and GetPacketResponse
- [x] proto/packet.proto: Write ListPacketsRequest and ListPacketsResponse with pagination
- [x] proto/packet.proto: Write UpdatePacketStatusRequest and DeletePacketRequest
- [x] proto/packet.proto: Write PacketStore service definition (5 RPCs)
- [x] proto/route.proto: Write Contact message (8 fields)
- [x] proto/route.proto: Write Route message (10 fields)
- [x] proto/route.proto: Write ContactGraph message
- [x] proto/route.proto: Write ComputeRouteRequest and ComputeRouteResponse
- [x] proto/route.proto: Write GetRoutesRequest and GetRoutesResponse
- [x] proto/route.proto: Write UpdateContactGraphRequest
- [x] proto/route.proto: Write SearchSimilarRoutesRequest and Response
- [x] proto/route.proto: Write RouteFilter and RouteUpdate messages
- [x] proto/route.proto: Write Router service definition (6 RPCs with streaming)
- [x] proto/analytics.proto: Write AnalyticsQueryType enum (5 types)
- [x] proto/analytics.proto: Write TimeRange message
- [x] proto/analytics.proto: Write DeliveryStats message (8 fields)
- [x] proto/analytics.proto: Write NetworkHealth message with NodeHealth
- [x] proto/analytics.proto: Write RouteEfficiency message
- [x] proto/analytics.proto: Write AnalyticsQueryRequest and Response
- [x] proto/analytics.proto: Write Analytics service definition (5 RPCs)
- [x] proto/gateway.proto: Write HealthCheckRequest and Response
- [x] proto/gateway.proto: Write Gateway service definition (8 RPCs)

### Phase 4: Router Service — Rust (35 tasks)
- [x] services/router/Cargo.toml: Write [package] metadata
- [x] services/router/Cargo.toml: Write [[bin]] target
- [x] services/router/Cargo.toml: Write [dependencies] (tokio, axum, tonic, arrow, datafusion, fred, tracing, etc.)
- [x] services/router/Cargo.toml: Write [build-dependencies] for tonic-build
- [x] services/router/src/main.rs: Write tokio::main entry point
- [x] services/router/src/main.rs: Write tracing_subscriber initialization
- [x] services/router/src/main.rs: Write Config::from_env and DragonflyStore init
- [x] services/router/src/main.rs: Write Axum Router with 7 route handlers
- [x] services/router/src/main.rs: Write TcpListener bind and serve
- [x] services/router/src/config.rs: Write Config struct with 4 fields
- [x] services/router/src/config.rs: Write Config::from_env() with defaults
- [x] services/router/src/error.rs: Write AppError enum (4 variants)
- [x] services/router/src/error.rs: Write IntoResponse impl with JSON error body
- [x] services/router/src/handler.rs: Write health() handler
- [x] services/router/src/handler.rs: Write compute_route() with ComputeRouteRequest
- [x] services/router/src/handler.rs: Write list_routes() handler
- [x] services/router/src/handler.rs: Write create_route() with 201 status
- [x] services/router/src/handler.rs: Write get_route() with NotFound error
- [x] services/router/src/handler.rs: Write delete_route() handler
- [x] services/router/src/handler.rs: Write search_similar() handler
- [x] services/router/src/handler.rs: Write list_contacts() handler
- [x] services/router/src/handler.rs: Write update_contacts() handler
- [x] services/router/src/route.rs: Write Route struct (10 fields)
- [x] services/router/src/route.rs: Write Contact struct (8 fields)
- [x] services/router/src/route.rs: Write RouteService struct and new()
- [x] services/router/src/route.rs: Write compute_route() stub
- [x] services/router/src/route.rs: Write get_routes() stub
- [x] services/router/src/route.rs: Write update_contact_graph() stub
- [x] services/router/src/storage.rs: Write DragonflyStore struct with RedisClient
- [x] services/router/src/storage.rs: Write new() constructor with connection test
- [x] services/router/src/storage.rs: Write get<T>() generic deserializer
- [x] services/router/src/storage.rs: Write set<T>() with optional TTL
- [x] services/router/src/storage.rs: Write delete() and exists() helpers
- [x] services/router/src/storage.rs: Write incr() counter helper
- [x] services/router/Dockerfile: Write multi-stage build (builder + runtime)

### Phase 5: Cache Service — Rust (9 tasks)
- [x] services/cache/Cargo.toml: Write [package] metadata
- [x] services/cache/Cargo.toml: Write [dependencies] (tokio, axum, fred, serde, tracing)
- [x] services/cache/src/main.rs: Write CacheState struct with RedisClient
- [x] services/cache/src/main.rs: Write tokio::main with Dragonfly connection
- [x] services/cache/src/main.rs: Write health() handler
- [x] services/cache/src/main.rs: Write cache_get() handler
- [x] services/cache/src/main.rs: Write CacheSetRequest and cache_set() handler
- [x] services/cache/src/main.rs: Write cache_delete() handler
- [x] services/cache/Dockerfile: Write multi-stage build

### Phase 6: Packet Store Service — Rust (10 tasks)
- [x] services/packet-store/Cargo.toml: Write [package] and [dependencies]
- [x] services/packet-store/src/main.rs: Write Packet struct (11 fields)
- [x] services/packet-store/src/main.rs: Write StoreState with RwLock<HashMap>
- [x] services/packet-store/src/main.rs: Write health() handler
- [x] services/packet-store/src/main.rs: Write CreatePacketRequest and create_packet()
- [x] services/packet-store/src/main.rs: Write list_packets() handler
- [x] services/packet-store/src/main.rs: Write get_packet() handler
- [x] services/packet-store/src/main.rs: Write UpdatePacketRequest and update_packet()
- [x] services/packet-store/src/main.rs: Write delete_packet() handler
- [x] services/packet-store/Dockerfile: Write multi-stage build

### Phase 7: Auth Service — Go (18 tasks)
- [x] services/auth/go.mod: Write module declaration and Go version
- [x] services/auth/go.mod: Write require block (gin, jwt, liboqs)
- [x] services/auth/cmd/auth-server/main.go: Write main() with config load and router setup
- [x] services/auth/internal/config/config.go: Write Config struct (4 fields)
- [x] services/auth/internal/config/config.go: Write Load() with getEnv helper
- [x] services/auth/internal/handler/handler.go: Write Handler struct and SetupRouter()
- [x] services/auth/internal/handler/handler.go: Write LoginRequest and TokenResponse types
- [x] services/auth/internal/handler/handler.go: Write Claims struct with JWT
- [x] services/auth/internal/handler/handler.go: Write health() handler
- [x] services/auth/internal/handler/handler.go: Write login() with JWT generation
- [x] services/auth/internal/handler/handler.go: Write refresh() handler
- [x] services/auth/internal/handler/handler.go: Write verify() handler
- [x] services/auth/internal/crypto/pqc.go: Write PQCKeys struct
- [x] services/auth/internal/crypto/pqc.go: Write GeneratePQCKeyPair() stub
- [x] services/auth/internal/crypto/pqc.go: Write Encapsulate() stub
- [x] services/auth/internal/crypto/pqc.go: Write Decapsulate() stub
- [x] services/auth/Dockerfile: Write multi-stage Go build
- [x] services/auth/Dockerfile: Write EXPOSE 8085 and CMD

### Phase 8: Vector Index Service — Python (12 tasks)
- [x] services/vector-index/pyproject.toml: Write [project] metadata
- [x] services/vector-index/pyproject.toml: Write dependencies (fastapi, qdrant, sentence-transformers)
- [x] services/vector-index/pyproject.toml: Write [build-system] with hatchling
- [x] services/vector-index/src/main.py: Write lifespan() with Qdrant collection init
- [x] services/vector-index/src/main.py: Write health() endpoint
- [x] services/vector-index/src/main.py: Write RouteEmbedding Pydantic model (8 fields)
- [x] services/vector-index/src/main.py: Write SearchRequest and SearchResult models
- [x] services/vector-index/src/main.py: Write compute_route_vector() feature hasher
- [x] services/vector-index/src/main.py: Write POST /api/v1/vector/index endpoint
- [x] services/vector-index/src/main.py: Write POST /api/v1/vector/search endpoint
- [x] services/vector-index/src/main.py: Write DELETE /api/v1/vector/{route_id} endpoint
- [x] services/vector-index/Dockerfile: Write pip install and uvicorn CMD

### Phase 9: Analytics Service — Python (10 tasks)
- [x] services/analytics/pyproject.toml: Write [project] metadata
- [x] services/analytics/pyproject.toml: Write dependencies (fastapi, duckdb, pandas)
- [x] services/analytics/src/main.py: Write lifespan() with DuckDB table creation (3 tables)
- [x] services/analytics/src/main.py: Write health() endpoint
- [x] services/analytics/src/main.py: Write DeliveryStats Pydantic model (8 fields)
- [x] services/analytics/src/main.py: Write NodeHealth and NetworkHealth models
- [x] services/analytics/src/main.py: Write GET /api/v1/analytics/delivery-stats with DuckDB query
- [x] services/analytics/src/main.py: Write GET /api/v1/analytics/network-health
- [x] services/analytics/src/main.py: Write GET /api/v1/analytics/route-efficiency
- [x] services/analytics/Dockerfile: Write pip install and uvicorn CMD

### Phase 10: Federated Learner Service — Python (10 tasks)
- [x] services/federated-learner/pyproject.toml: Write [project] metadata
- [x] services/federated-learner/pyproject.toml: Write dependencies (flwr, torch, numpy)
- [x] services/federated-learner/src/main.py: Write RoutePredictionModel nn.Module
- [x] services/federated-learner/src/main.py: Write RouteFeatures Pydantic model
- [x] services/federated-learner/src/main.py: Write PredictionResult model
- [x] services/federated-learner/src/main.py: Write health() endpoint
- [x] services/federated-learner/src/main.py: Write POST /api/v1/ml/predict endpoint
- [x] services/federated-learner/src/main.py: Write POST /api/v1/ml/train-round endpoint
- [x] services/federated-learner/src/main.py: Write GET /api/v1/ml/model-info endpoint
- [x] services/federated-learner/Dockerfile: Write pip install and uvicorn CMD

### Phase 11: Docker Compose (13 tasks)
- [x] deploy/docker-compose.yml: Write version and networks (dtn-network with subnet)
- [x] deploy/docker-compose.yml: Write nginx-gateway service with ports and depends_on
- [x] deploy/docker-compose.yml: Write router service with env vars and healthcheck
- [x] deploy/docker-compose.yml: Write cache service with Dragonfly dependency
- [x] deploy/docker-compose.yml: Write packet-store service
- [x] deploy/docker-compose.yml: Write vector-index service with Qdrant dependency
- [x] deploy/docker-compose.yml: Write analytics service with DuckDB volume
- [x] deploy/docker-compose.yml: Write auth service with JWT_SECRET env
- [x] deploy/docker-compose.yml: Write federated-learner service
- [x] deploy/docker-compose.yml: Write dragonfly service with Redis healthcheck
- [x] deploy/docker-compose.yml: Write qdrant service with volume mount
- [x] deploy/docker-compose.yml: Write otel-collector service with config mount
- [x] deploy/docker-compose.yml: Write volumes declarations (analytics-data, qdrant-data)

### Phase 12: Observability (4 tasks)
- [x] observability/otel-collector.yml: Write receivers (otlp grpc+http)
- [x] observability/otel-collector.yml: Write processors (batch, memory_limiter, attributes)
- [x] observability/otel-collector.yml: Write exporters (logging, otlp/phoenix, prometheus, file)
- [x] observability/otel-collector.yml: Write service pipelines (traces, metrics)

### Phase 13: Security — Cilium eBPF Policies (4 tasks)
- [x] deploy/cilium/network-policies.yml: Write dtn-router-policy ingress/egress
- [x] deploy/cilium/network-policies.yml: Write dtn-packet-store-policy
- [x] deploy/cilium/network-policies.yml: Write dtn-auth-policy
- [x] deploy/cilium/network-policies.yml: Write dtn-default-deny policy

### Phase 14: CI/CD Pipelines (14 tasks)
- [x] .github/workflows/ci.yml: Write lint job (Rust fmt+clippy, Python ruff, Go golangci-lint)
- [x] .github/workflows/ci.yml: Write build-router job
- [x] .github/workflows/ci.yml: Write build-cache job
- [x] .github/workflows/ci.yml: Write build-packet-store job
- [x] .github/workflows/ci.yml: Write build-vector-index job
- [x] .github/workflows/ci.yml: Write build-analytics job
- [x] .github/workflows/ci.yml: Write build-auth job
- [x] .github/workflows/ci.yml: Write build-federated-learner job
- [x] .github/workflows/ci.yml: Write docker-build matrix strategy job
- [x] .github/workflows/ci.yml: Write integration-tests job with health + API checks
- [x] .github/workflows/security.yml: Write trivy-scan matrix job
- [x] .github/workflows/security.yml: Write gosec job for Go
- [x] .github/workflows/security.yml: Write cargo-audit job for Rust
- [x] .github/workflows/security.yml: Write pip-audit job for Python

### Phase 15: Release Pipeline (3 tasks)
- [x] .github/workflows/release.yml: Write build-and-push matrix with GHCR login
- [x] .github/workflows/release.yml: Write docker/metadata-action for semver tags
- [x] .github/workflows/release.yml: Write docker/build-push-action

### Phase 16: Documentation (8 tasks)
- [x] docs/architecture/ADR-001-openresty-gateway.md: Write Context section
- [x] docs/architecture/ADR-001-openresty-gateway.md: Write Decision with comparison table
- [x] docs/architecture/ADR-001-openresty-gateway.md: Write Consequences and Alternatives
- [x] docs/CONTRIBUTING.md: Write development setup, code style, commit conventions, PR process
- [x] docs/runbooks/deployment.md: Write local dev, stopping, health checks, logs, rebuild, troubleshooting
- [x] docs/runbooks/kubernetes.md: Write Helm and kubectl deployment instructions
- [x] .env.example: Write all environment variable defaults
- [x] .gitignore: Update for Rust (target/), Python (.venv/, .pytest_cache/), Go (go.sum), Docker, DuckDB

### Phase 17: Final (2 tasks)
- [x] README.md: Write architecture diagram, services table, quick start, API endpoints, tech stack
- [x] Remove src/.gitkeep and tests/.gitkeep (no longer needed)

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
