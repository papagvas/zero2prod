# zero2prod

An email newsletter API based on [*Zero to Production in Rust*](https://www.zero2prod.com/), built with **Axum**, **SQLx**, **Docker** and **PostgreSQL**.

```bash
docker compose up --build
```

## Completed Chapters

- [x] **Chapter 1: Getting Started** — Toolchain, CI checks, and local workflow setup
- [x] **Chapter 2: Building an Email Newsletter** — Problem domain and user stories
- [x] **Chapter 3: Sign Up a New Subscriber** — Axum routing (`GET /health_check`, `POST /subscriptions`), SQLx + PostgreSQL persistence, and black-box integration tests
- [x] **Chapter 4: Telemetry** — Structured JSON logging (`tracing` + Bunyan formatting), `tower-http` request-ID and trace middleware, and `secrecy`
- [x] **Chapter 5: Going Live** — Multi-stage `Dockerfile` (`SQLX_OFFLINE=true`), hierarchical YAML/`APP_` configuration, and `compose.yaml`

