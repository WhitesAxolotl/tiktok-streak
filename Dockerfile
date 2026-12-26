FROM rust:latest AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
    chromium \
    chromium-driver \
    ca-certificates \
    tzdata \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/tiktok /app/tiktok
ENV TZ=Asia/Bangkok
CMD ["sh", "-c", "chromedriver --port=9515 & exec /app/tiktok"]
