# Production image: one Rust binary plus the built frontend.
#
# Stages:
#   frontend - Node builds public/build with Vite
#   builder  - Rust compiles the release binary (migrations are compiled in)
#   runtime  - slim Debian with the binary, public/, resources/views/, storage/

ARG RUST_VERSION=1
ARG NODE_VERSION=24

# ---------------------------------------------------------------------------
FROM node:${NODE_VERSION}-bookworm-slim AS frontend

WORKDIR /app

COPY package.json package-lock.json .npmrc ./
RUN npm ci --no-audit --no-fund

COPY vite.config.ts tsconfig.json components.json ./
COPY resources ./resources
COPY public ./public
RUN npm run build

# ---------------------------------------------------------------------------
FROM rust:${RUST_VERSION}-bookworm AS builder

WORKDIR /app
# Keep build artifacts inside the image instead of the shared cache that
# .cargo/config.toml sets up for local development.
ENV CARGO_BUILD_BUILD_DIR=/app/target

# Build the dependencies first so they're cached until Cargo.lock changes.
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo ./.cargo
RUN mkdir -p src database/migrations database/schema database/seeders \
    && echo 'fn main() {}' > src/main.rs \
    && touch src/lib.rs \
    && cargo build --release --locked \
    && rm -rf src

COPY src ./src
COPY database ./database
RUN touch src/main.rs src/lib.rs \
    && cargo build --release --locked \
    && cp target/release/lms /usr/local/bin/lms

# ---------------------------------------------------------------------------
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates tzdata wget \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 1000 lms

WORKDIR /app

COPY --from=builder /usr/local/bin/lms /app/lms
COPY --from=frontend /app/public ./public
COPY resources/views ./resources/views
COPY --chown=lms:lms storage ./storage

ENV APP_BASE_PATH=/app \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    LOG_CHANNEL=stderr

USER lms
EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD wget -qO- http://127.0.0.1:8000/up >/dev/null || exit 1

CMD ["/app/lms"]
