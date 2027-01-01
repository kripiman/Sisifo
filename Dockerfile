# syntax=docker/dockerfile:1

# Las imágenes base van fijadas por hash; Dependabot propone los cambios.
# La versión va también en `packageManager` de web/package.json: si no coinciden, pnpm descarga esa.
FROM ghcr.io/pnpm/pnpm:12.30.1@sha256:3124aecab7198bf53e203bad0cb9bb21e07840bffaad6482737bc7ec28c4a448 AS pnpm

FROM node:22-trixie-slim@sha256:45721e27b64d8e502e2f73c1662ecc4ec1e21da6c750402cbff7b508b4e42298 AS web
WORKDIR /src/web
COPY --from=pnpm /opt/pnpm /opt/pnpm
RUN ln -s /opt/pnpm/pnpm /usr/local/bin/pnpm
COPY web/package.json web/pnpm-lock.yaml web/pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile --ignore-scripts
COPY web/ ./
RUN pnpm run build

# La versión mínima de Cargo.toml (rust-version): si deja de compilar, el dato está mal.
FROM rust:1.101-slim-trixie@sha256:80ef3a39857119e38e07dec5b547e64e0834a0454a94786fd3b4addf82d18f97 AS rust
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
COPY --from=web /src/web/build web/build
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p radar \
    && cp target/release/radar /usr/local/bin/radar

FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979 AS obscura
ARG OBSCURA_VERSION=v0.2.9
ARG OBSCURA_SHA256=4404ed0ca6f96152a1f57aae2dc3dd41e138da16ac5182d03cdec97a2de28d2f
ADD --checksum=sha256:${OBSCURA_SHA256} \
    https://github.com/h4ckf0r0day/obscura/releases/download/${OBSCURA_VERSION}/obscura-x86_64-linux-stealth.tar.gz \
    /tmp/obscura.tar.gz
RUN mkdir /opt/obscura && tar -xzf /tmp/obscura.tar.gz -C /opt/obscura

FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979
# procps: radar mata el árbol de obscura con `kill`. tini: radar no maneja SIGTERM como PID 1.
# hadolint ignore=DL3008
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl procps tini tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 1000 --create-home radar \
    && install -d -o radar -g radar /data
COPY --from=obscura /opt/obscura/ /usr/local/bin/
COPY --from=rust /usr/local/bin/radar /usr/local/bin/radar

# 0.0.0.0 vale solo dentro del contenedor: publica el puerto siempre en 127.0.0.1 (ver SECURITY.md).
ENV TZ=America/Santiago \
    DB_PATH=/data/radar.db \
    HTTP_BIND=0.0.0.0:8787 \
    DESKTOP_NOTIFY=false \
    OBSCURA_BIN=/usr/local/bin/obscura
USER 1000:1000
WORKDIR /data
VOLUME /data
EXPOSE 8787
# hadolint ignore=DL3025
HEALTHCHECK --interval=30s --timeout=5s --start-period=5s \
    CMD curl -fsS "http://127.0.0.1:${HTTP_BIND##*:}/api/salud" || exit 1
ENTRYPOINT ["tini", "--", "radar"]
CMD ["serve"]
