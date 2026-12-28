# syntax=docker/dockerfile:1
FROM rust:1.99-slim-trixie AS rust
WORKDIR /build
RUN apt-get update && apt-get install -y --no-install-recommends build-essential cmake && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY crates/core/ crates/core/
COPY src-tauri/Cargo.toml src-tauri/Cargo.toml
RUN mkdir -p src-tauri/src && touch src-tauri/src/lib.rs src-tauri/src/main.rs
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/build/target \
    CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
    cargo build --jobs 3 --locked --release --bin nexus-collector --bin video-collector -p nexus-stats-core \
    && cp target/release/nexus-collector target/release/video-collector /usr/local/bin/

FROM python:3.13-slim-trixie
ENV PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1 NSD_DATA_DIR=/data
WORKDIR /opt/relay
COPY server/requirements.txt .
RUN pip install --no-cache-dir --disable-pip-version-check -r requirements.txt \
    && mkdir /data && chown 10001:10001 /data
COPY --from=rust /usr/local/bin/nexus-collector /usr/local/bin/
COPY --from=rust /usr/local/bin/video-collector /usr/local/bin/
COPY server/ ./
USER 10001:10001
RUN python manage.py test && python manage.py makemigrations --dry-run --check --settings=portal.test_settings
ENTRYPOINT ["python", "launch.py"]
