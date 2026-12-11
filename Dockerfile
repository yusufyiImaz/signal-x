FROM rust:1-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends iputils-ping \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/pentester .
COPY --from=builder /app/static ./static
ENV SIGNALX_HOST=0.0.0.0
EXPOSE 3000
CMD ["./pentester"]
