# syntax=docker/dockerfile:1.6

FROM node:24-alpine AS admin-builder

WORKDIR /src/admin

COPY admin/package*.json ./
RUN npm ci

COPY admin/ ./
RUN npm run build

FROM rust:1-bookworm AS api-builder

WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    cargo build --release && \
    cp /src/target/release/beacon-api /out-beacon-api

FROM debian:bookworm-slim AS runner

RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates tzdata && \
    rm -rf /var/lib/apt/lists/* && \
    groupadd --system app && \
    useradd --system --gid app --home-dir /app app

WORKDIR /app

COPY --from=api-builder /out-beacon-api /app/beacon-api
COPY --from=admin-builder /src/admin/dist /app/admin/dist

USER app

EXPOSE 3002

ENTRYPOINT ["/app/beacon-api"]
