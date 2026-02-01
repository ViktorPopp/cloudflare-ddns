# does not work, i think you can add env variables in a docker compose file

FROM rust:1.92.0 AS builder
WORKDIR /src
COPY . .
RUN cargo build --release

FROM debian:trixie-slim
WORKDIR /app
COPY --from=builder /src/target/release/cloudflare-ddns /app/cloudflare-ddns
CMD ["/app/cloudflare-ddns"]
