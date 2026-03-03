# Stage 1: Build release binary
FROM docker.io/rust:1.93.1-alpine as builder

RUN apk add --no-cache musl-dev pkgconfig openssl-dev

WORKDIR /usr/src/app
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

# Stage 2: Minimal Alpine runtime
FROM docker.io/alpine:3.21

RUN apk add --no-cache libgcc libstdc++ openssl ca-certificates

WORKDIR /app
COPY --from=builder /usr/src/app/target/release/rust_api .

EXPOSE 8080
CMD ["./rust_api"]
