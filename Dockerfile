FROM rust:1.89-slim-bookworm AS builder

WORKDIR /app

# The whole workspace is needed: every member is listed in Cargo.toml and the
# migrations are embedded into the binary at compile time.
COPY . .

RUN cargo build --release --locked --bin api

# Runtime stage
FROM debian:bookworm-slim

# CA certificates are needed for outgoing HTTPS (Stripe)
RUN apt-get update && apt-get install -y ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -r -s /bin/false appuser

COPY --from=builder /app/target/release/api /usr/local/bin/api

USER appuser

EXPOSE 3000

# Migrations run automatically on startup
CMD ["api"]
