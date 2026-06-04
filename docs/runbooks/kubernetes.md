# Kubernetes Deployment

## Prerequisites

- Kubernetes 1.28+
- Helm 3.x
- Cilium CNI installed

## Deploy with Helm

```bash
helm install dtn-router ./deploy/helm/dtn-router -n dtn --create-namespace
```

## Deploy with kubectl

```bash
kubectl apply -f deploy/k8s/
```

## Verify

```bash
kubectl get pods -n dtn
kubectl get svc -n dtn
```

## Network Policies

Apply Cilium network policies:

```bash
kubectl apply -f deploy/cilium/network-policies.yml
```
