# syntax=docker/dockerfile:1

FROM node:22-trixie-slim AS web
WORKDIR /src/web
COPY web/package.json web/package-lock.json web/.npmrc ./
RUN npm ci --ignore-scripts
COPY web/ ./
RUN npm run build

# La versión mínima de Cargo.toml (rust-version): si deja de compilar, el dato está mal.
FROM rust:1.92-slim-trixie AS rust
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
COPY --from=web /src/web/build web/build
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p radar \
    && cp target/release/radar /usr/local/bin/radar

FROM debian:trixie-slim AS obscura
ARG OBSCURA_VERSION=v0.2.9
ARG OBSCURA_SHA256=4404ed0ca6f96152a1f57aae2dc3dd41e138da16ac5182d03cdec97a2de28d2f
ADD --checksum=sha256:${OBSCURA_SHA256} \
    https://github.com/h4ckf0r0day/obscura/releases/download/${OBSCURA_VERSION}/obscura-x86_64-linux-stealth.tar.gz \
    /tmp/obscura.tar.gz
RUN mkdir /opt/obscura && tar -xzf /tmp/obscura.tar.gz -C /opt/obscura

FROM debian:trixie-slim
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
