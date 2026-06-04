# Contributing to solar-system-packet-router

## Development Setup

1. Install prerequisites:
   - Docker & Docker Compose
   - Rust toolchain (for router, cache, packet-store)
   - Python 3.12+ (for vector-index, analytics, federated-learner)
   - Go 1.22+ (for auth)

2. Clone and start:
   ```bash
   git clone https://github.com/quantumworld-dpdns-io/solar-system-packet-router.git
   cd solar-system-packet-router
   cp .env.example .env
   docker compose -f deploy/docker-compose.yml up -d
   ```

## Code Style

- **Rust**: Follow `rustfmt` defaults, `clippy` with no warnings
- **Python**: Follow `ruff` defaults (line length 88)
- **Go**: Follow `golangci-lint` defaults
- **Lua**: Follow OpenResty conventions (2-space indent)

## Commit Messages

Use conventional commits:
- `feat(router): add contact graph parser`
- `fix(cache): handle Dragonfly connection timeout`
- `docs(adr): add OpenResty gateway decision`

## Pull Request Process

1. Fork the repository and create your feature branch from `main`
2. Make your changes with clear, descriptive commits
3. Ensure all CI checks pass (lint, build, tests)
4. Open a PR describing what you changed and why
5. Request review from maintainers

## Testing

- **Unit tests**: Run with `cargo test`, `pytest`, `go test`
- **Integration tests**: Run `docker compose -f deploy/docker-compose.yml up` and test endpoints
- **E2E tests**: Located in `tests/e2e/`
