# ADR-001: OpenResty (Nginx + Lua) API Gateway

## Status

Accepted

## Context

The Solar System Packet Router needs an API gateway that handles:
- REST reverse proxy to backend microservices
- gRPC pass-through for inter-service communication
- SSL/TLS termination
- Rate limiting per tenant
- JWT + PQC token validation at the edge
- CORS handling
- OpenTelemetry trace context injection
- Dynamic routing without restarts

## Decision

Use **OpenResty** (Nginx + Lua) as the API gateway instead of a custom Go/Node.js gateway service.

### Rationale

| Criterion | OpenResty | Custom Gateway | Kong |
|-----------|-----------|----------------|------|
| Performance | Excellent (Nginx core) | Good | Good |
| Lua scripting | Yes (ngx API) | No | Yes (limited) |
| gRPC support | Yes (HTTP/2) | Custom impl | Yes |
| Rate limiting | Lua + shared dict | Custom impl | Plugin |
| Dynamic routing | Lua + reload | Code change | Admin API |
| Operational complexity | Low | High | Medium |
| Cost | Free | Dev time | Free tier limited |

OpenResty provides the programmability of Lua with the battle-tested performance of Nginx, without the overhead of a separate application process.

## Consequences

- Lua modules must be tested separately from backend services
- OpenResty worker processes share no state (use shared dicts or Dragonfly)
- Lua code is harder to debug than Go/Python
- Rate limiting is per-worker (use Redis/Dragonfly for distributed)
- Dynamic route config can be reloaded via `nginx -s reload`

## Alternatives Considered

1. **Custom Go gateway**: Full control but reinvents Nginx features
2. **Kong**: Feature-rich but adds operational overhead and plugin licensing
3. **Envoy**: Powerful but complex configuration, better for service mesh
4. **Traefik**: Good for K8s but less Lua extensibility

## References

- OpenResty docs: https://openresty.org
- Nginx gRPC: https://docs.nginx.com/nginx/admin-guide/load-balancer/grpc/
