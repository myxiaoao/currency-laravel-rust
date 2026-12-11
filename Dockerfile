# Dependency caching with cargo-chef: the cook layer only rebuilds when Cargo.toml/Cargo.lock change
FROM lukemathwalker/cargo-chef:latest-rust-1-slim-bookworm AS chef
WORKDIR /app

FROM chef AS planner
COPY Cargo.toml Cargo.lock ./
COPY .cargo ./.cargo
COPY src ./src
RUN cargo chef prepare --recipe-path recipe.json

# Build stage
FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
COPY .cargo ./.cargo
RUN cargo chef cook --release --locked --recipe-path recipe.json

COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

RUN apt-get update && \
	apt-get install -y --no-install-recommends ca-certificates && \
	rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/currency-converter-api ./
COPY public ./public
COPY storage ./storage

ENV APP_ENV=production \
	APP_DEBUG=false \
	SERVER_HOST=0.0.0.0 \
	SERVER_PORT=8000 \
	CACHE_STORE=redis

EXPOSE 8000

# Load today's rates before serving, but serve anyway if the ECB is unreachable...
CMD ["sh", "-c", "./currency-converter-api rates:update || true; exec ./currency-converter-api"]
