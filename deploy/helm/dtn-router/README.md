# DTN Router Helm Chart

Helm chart for deploying the Solar System Packet Router on Kubernetes.

## Installation

```bash
helm install dtn-router ./deploy/helm/dtn-router -n dtn --create-namespace
```

## Configuration

| Parameter | Description | Default |
|-----------|-------------|---------|
| `router.replicaCount` | Router replicas | `3` |
| `router.service.httpPort` | Router HTTP port | `8080` |
| `router.service.grpcPort` | Router gRPC port | `9090` |
| `cache.replicaCount` | Cache replicas | `2` |
| `packetStore.persistence.enabled` | Enable PVC | `true` |
| `auth.jwtSecret` | JWT secret key | `change-me` |
| `nginx.service.type` | Service type | `LoadBalancer` |

## Production

```bash
helm install dtn-router ./deploy/helm/dtn-router \
  -f deploy/helm/dtn-router/values-production.yaml \
  -n dtn --create-namespace
```
