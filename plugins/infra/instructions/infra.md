## Infrastructure (containers and deployment)
- Dockerfiles: exact-tag or digest base images (no `:latest`), a non-root `USER`, a `HEALTHCHECK`, no secrets in `ENV`/`ARG`.
- Kubernetes workload manifests (`deployment.yaml`, `statefulset.yaml`, ...): `runAsNonRoot`, `readOnlyRootFilesystem`, `allowPrivilegeEscalation: false`, never `privileged`, resource requests and limits, liveness and readiness probes. Keep a default-deny NetworkPolicy and add one allow rule per dependency.
- Compose is for local use only; no privileged containers, host networking or Docker socket mounts.
- GitHub workflows declare `permissions:` and pin third-party actions to a full commit SHA.
- Validate offline: `docker compose -f deploy/docker-compose.yml config -q`, `kubectl kustomize deploy/k8s`, then `pes validate`.
