# Winnow — Customer Acquisition Intelligence

Winnow helps technical founders discover, qualify, and act on genuine customer opportunities with evidence-backed, human-approved workflows.

```text
Release signal → Classification → Customer impact → Recommendation → Approval → Action → Outcome
```

The active implementation is a Rust API foundation for technical B2B SaaS, API, developer-tool, infrastructure, data, AI, and security products.

## Current status

- Rust API with health and readiness routes.
- Protected signal creation and retrieval under `/v2/signals`.
- Deterministic release classification with confidence, evidence, and review flags.
- Input validation and route-level tests.
- Postgres persistence, GitHub ingestion, customer-impact analysis, and the Next.js dashboard are next slices.

## Repository layout

```text
Winnow/
├── backend-rs/
│   ├── Cargo.toml
│   └── src/
│       ├── config.rs
│       ├── state.rs
│       ├── domain/
│       │   ├── signal.rs
│       │   └── classification.rs
│       └── http/
│           ├── auth.rs
│           ├── health.rs
│           └── signals.rs
├── frontend/              # Planned Next.js dashboard
└── assets/
```

## API

Health endpoints are public:

| Method | Path | Description |
|---|---|---|
| `GET` | `/health` | Process health |
| `GET` | `/ready` | Readiness check |

Signal endpoints require `Authorization: Bearer <BRANDMELD_API_TOKEN>`:

| Method | Path | Description |
|---|---|---|
| `POST` | `/v2/signals` | Create a validated signal |
| `GET` | `/v2/signals/{id}` | Read a signal |
| `POST` | `/v2/signals/{id}/classify` | Classify a signal |
| `POST` | `/v2/signals/mock-github-release` | Create a development fixture |

## Run locally

Requirements: Rust stable toolchain and a running PostgreSQL instance.

```powershell
cd backend-rs
$env:DATABASE_URL = "postgres://winnow:winnow@127.0.0.1:5432/winnow"
$env:BRANDMELD_API_TOKEN = "local-dev-token"
$env:BRANDMELD_ORGANIZATION_ID = "00000000-0000-0000-0000-000000000001"
cargo run
```

The service listens on `0.0.0.0:$PORT` when `PORT` is set, or port `8081` otherwise. `BRANDMELD_HOST` and `BRANDMELD_PORT` remain supported for local overrides.

Example:

```powershell
$headers = @{ Authorization = "Bearer local-dev-token" }
Invoke-RestMethod -Method Post `
  -Uri http://127.0.0.1:8081/v2/signals/mock-github-release `
  -Headers $headers
```

## Tests

```powershell
cd backend-rs
cargo fmt --check
cargo test
```

## Deployment

The Rust service supports Cloud Run’s `PORT` variable and binds to `0.0.0.0`. A container definition and deployment script still need to be added.

## Product direction

Winnow is not a generic social-posting tool. Its first wedge is helping technical B2B software teams discover genuine customer problems, qualify opportunities with evidence, and execute approved acquisition actions.
