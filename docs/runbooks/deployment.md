# Deployment Runbook

## Local Development

```bash
cp .env.example .env
docker compose -f deploy/docker-compose.yml up -d
docker compose -f deploy/docker-compose.yml logs -f
```

## Stopping Services

```bash
docker compose -f deploy/docker-compose.yml down
docker compose -f deploy/docker-compose.yml down -v  # Remove volumes too
```

## Checking Service Health

```bash
# All services
curl http://localhost/health
curl http://localhost:8080/health   # Router
curl http://localhost:8081/health   # Cache
curl http://localhost:8082/health   # Packet Store
curl http://localhost:8085/health   # Auth

# Docker status
docker compose -f deploy/docker-compose.yml ps
```

## Viewing Logs

```bash
# All services
docker compose -f deploy/docker-compose.yml logs -f

# Specific service
docker compose -f deploy/docker-compose.yml logs -f router
docker compose -f deploy/docker-compose.yml logs -f nginx-gateway
```

## Rebuilding After Changes

```bash
docker compose -f deploy/docker-compose.yml up -d --build <service-name>
```

## Troubleshooting

### Service won't start
1. Check logs: `docker compose logs <service>`
2. Verify dependencies are healthy: `docker compose ps`
3. Check port conflicts: `lsof -i :<port>`

### Dragonfly connection refused
1. Verify Dragonfly is running: `docker compose ps dragonfly`
2. Check Dragonfly logs: `docker compose logs dragonfly`
3. Test connection: `redis-cli -h localhost -p 6379 ping`

### Gateway returns 502
1. Check upstream service health
2. Verify Nginx config: `docker exec dtn-nginx-gateway nginx -t`
3. Check Nginx error logs: `docker compose logs nginx-gateway`
