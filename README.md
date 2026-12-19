<div align="center">

# CloseLine API (`Closeline_BE`)

**Real-time backend for a B2B sales call co-pilot.**

[![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Axum](https://img.shields.io/badge/Axum-18181B?style=flat-square&logo=rust&logoColor=white)](https://github.com/tokio-rs/axum)
[![Tokio](https://img.shields.io/badge/Tokio-0F172A?style=flat-square&logo=rust&logoColor=white)](https://tokio.rs/)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-4169E1?style=flat-square&logo=postgresql&logoColor=white)](https://www.postgresql.org/)
[![Docker](https://img.shields.io/badge/Docker-2496ED?style=flat-square&logo=docker&logoColor=white)](https://www.docker.com/)

Persists call sessions and turns, streams turn/rebuttal events over WebSockets, generates playbook-grounded rebuttals with model fallback, and produces post-call scorecards.

</div>

---

## Tech Stack

- **Runtime & Web Framework:** Rust, Axum, Tokio
- **Database & Migrations:** PostgreSQL, SQLx
- **Real-Time Transport:** WebSockets (turn & rebuttal event streaming)
- **AI Pipeline:** LLM client with retries, fallback model routing, playbook-grounded rebuttals, and post-call grading
- **Containerization:** Docker & Docker Compose

---

## Architecture

```text
Closeline_BE/
├── Dockerfile
├── docker-compose.yml
├── migrations/
├── src/
│   ├── config.rs          # Env parsing, CORS allowlist, HTTP client timeouts, AppState
│   ├── error.rs           # API error mapping
│   ├── main.rs            # Router setup, CORS layer, DB pool, migrations, server bind
│   ├── models.rs          # Session, turn, rebuttal, scorecard, and WS event DTOs
│   ├── routes/            # REST endpoints (health, sessions, history, end/grade)
│   ├── services/          # LLM client (retries + fallback model), rebuttal & grader logic
│   └── ws/                # WebSocket upgrade and hardened handle_socket loop
```

---

## Module Overview

| Path | Responsibility |
| :--- | :--- |
| **`src/config.rs`** | Environment parsing, CORS allowlist, HTTP client timeouts, and shared `AppState`. |
| **`src/error.rs`** | Centralized API error mapping and HTTP status responses. |
| **`src/main.rs`** | Router composition, CORS middleware, SQLx pool initialization, migrations, and bind. |
| **`src/models.rs`** | Session, turn, rebuttal, scorecard DTOs, and WebSocket event payloads. |
| **`src/routes/`** | REST handlers for health checks, session lifecycle, history, and end-of-call grading. |
| **`src/services/`** | LLM client (retries + fallback model), rebuttal synthesis, and scorecard grading. |
| **`src/ws/`** | WebSocket upgrade handshake and hardened `handle_socket` event loop. |
| **`migrations/`** | Versioned PostgreSQL schema migrations applied on startup. |

---

## Getting Started

### Prerequisites

- **Rust & Cargo** (stable toolchain)
- **Docker & Docker Compose** (for local PostgreSQL / containerized runs)
- **PostgreSQL** (if running outside Docker)

### Local Setup

```bash
# 1. Start PostgreSQL (and supporting services)
docker compose up -d db

# 2. Run the API server (migrations run via SQLx on startup)
cargo run
```

### Containerized Run

```bash
docker compose up --build
```

