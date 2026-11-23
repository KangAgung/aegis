# Aegis

Authentication & user management service, written in Rust.

- Registration with email verification
- Login with session management across devices
- Password reset and change, profile management, account deletion
- Admin user management
- Internal gRPC API for other services

## Getting started

### Prerequisites

- Rust 1.99 or newer
- `protoc` (Protocol Buffers compiler)
- Docker with Docker Compose
- [`sqlx-cli`](https://crates.io/crates/sqlx-cli)

### Setup

```bash
cp .env.example .env        # then fill in JWT_SECRET and REFRESH_TOKEN_HMAC_KEY
docker compose up -d        # PostgreSQL, Valkey, NATS
sqlx migrate run
cargo run
```

The HTTP API listens on `localhost:8080` and the gRPC API on `localhost:9090`.

To run Aegis in a container as well:

```bash
docker compose --profile app up --build
```

## Development

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Integration tests need the services from `docker compose up -d`.

After changing a SQL query, refresh the offline query cache and commit `.sqlx/`:

```bash
cargo sqlx prepare
```
