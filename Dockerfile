# ---------- chef: toolchain + build tools ----------
FROM rust:1.99-slim AS chef
RUN apt-get update \
 && apt-get install -y --no-install-recommends protobuf-compiler cmake \
 && rm -rf /var/lib/apt/lists/*
RUN cargo install cargo-chef --locked
WORKDIR /app

# ---------- planner: compute the dependency recipe ----------
FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ---------- builder: dependencies (cached layer), then the application ----------
FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

COPY . .
ENV SQLX_OFFLINE=true
RUN cargo build --release --locked --bin aegis

# ---------- runtime ----------
FROM ubuntu:26.04 AS runtime

RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/*

RUN groupadd --gid 10001 aegis \
 && useradd --uid 10001 --gid 10001 --no-create-home --shell /usr/sbin/nologin aegis

COPY --from=builder /app/target/release/aegis /usr/local/bin/aegis

USER 10001:10001

ENV APP_ENV=production \
    LOG_FORMAT=json \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8080 \
    GRPC_PORT=9090

EXPOSE 8080 9090

ENTRYPOINT ["/usr/local/bin/aegis"]
