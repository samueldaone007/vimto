# syntax=docker/dockerfile:1
# Production API image. Build context is the repository root (see
# infrastructure/docker-compose.prod.yml).

FROM rust:1.98.1-bookworm AS builder

WORKDIR /build

# Copy workspace manifests and every path the vimto-api build needs.
# Plain Docker layer caching is used; dependencies rebuild when sources change.
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY server/api ./server/api
# sqlx::migrate!("../../migrations") embeds migrations at compile time.
COPY migrations ./migrations

RUN cargo build --release --locked -p vimto-api

FROM debian:bookworm-slim AS runtime

# ca-certificates: outbound TLS (LiveKit API, future HTTPS calls).
# curl: container healthcheck against /healthz.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl libgcc-s1 \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 vimto \
    && useradd --system --uid 10001 --gid vimto --home-dir /nonexistent --shell /usr/sbin/nologin vimto

COPY --from=builder /build/target/release/vimto-api /usr/local/bin/vimto-api

ENV VIMTO_HOST=0.0.0.0 \
    VIMTO_PORT=8080

USER 10001:10001

EXPOSE 8080

CMD ["/usr/local/bin/vimto-api"]
