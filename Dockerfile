# -------------------------
# Stage 1: Build Rust Binary
# -------------------------
FROM docker.io/rust:1.93.1-slim AS builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config libssl-dev build-essential ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /usr/src/app

# Copy manifest to cache deps
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "// dummy" > src/lib.rs
RUN cargo build --release --locked || true

# Copy full source and build release
COPY src ./src
RUN cargo build --release --locked
RUN strip target/release/rust_api

# -------------------------
# Stage 2: Debian Trixie Runtime
# -------------------------
FROM docker.io/debian:trixie-slim

# Install runtime libraries
RUN apt-get update && apt-get install -y \
    ca-certificates libssl3t64 curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary from builder
COPY --from=builder /usr/src/app/target/release/rust_api .

# Create non-root user and adjust ownership
RUN useradd -m rustuser && chown rustuser:rustuser /app/rust_api
USER rustuser

# Expose port from environment
ENV RUST_PORT=8080
EXPOSE $RUST_PORT

# Optional healthcheck (pastikan ada endpoint /health)
HEALTHCHECK --interval=30s --timeout=5s --start-period=5s \
  CMD curl -f http://localhost:$RUST_PORT/health || exit 1

# Environment variables
ENV RUST_LOG=info
ENV RUST_CONFIG=./config.toml

# Run binary
CMD ["./rust_api"]
