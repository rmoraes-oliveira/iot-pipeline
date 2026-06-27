FROM rust:1.86-slim AS builder
WORKDIR /app
RUN apt-get update -qq && apt-get install --no-install-recommends -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update -qq && apt-get install --no-install-recommends -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists
COPY --from=builder /app/target/release/subscriber-rust /usr/local/bin/subscriber
CMD ["subscriber"]
