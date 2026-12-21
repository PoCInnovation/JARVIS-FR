FROM rust:1.95-slim-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

RUN cargo build --release --locked -p jarvis-core --bin jarvis-core

FROM debian:bookworm-slim AS runtime

RUN groupadd --system --gid 10001 jarvis \
    && useradd --system --uid 10001 --gid 10001 --no-create-home --shell /usr/sbin/nologin jarvis

COPY --from=builder /app/target/release/jarvis-core /usr/local/bin/jarvis-core

USER jarvis

ENV JARVIS_CORE_HOST=0.0.0.0
ENV JARVIS_CORE_PORT=7700

EXPOSE 7700

HEALTHCHECK --interval=10s --timeout=3s --start-period=5s --retries=3 \
    CMD ["/usr/local/bin/jarvis-core", "--healthcheck"]

ENTRYPOINT ["/usr/local/bin/jarvis-core"]
