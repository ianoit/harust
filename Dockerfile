# Stage 1: Build Frontend Assets
FROM node:20-slim AS frontend-builder
WORKDIR /app
COPY package*.json ./
RUN npm install
COPY . .
RUN npm run build

# Stage 2: Build Rust Binary
FROM rust:1.75-slim AS rust-builder
WORKDIR /app

# Install dependencies needed for compiling OpenSSL and others
RUN apt-get update && apt-get install -y pkg-config libssl-dev

COPY . .
# Copy compiled frontend assets from Stage 1 (if they are stored in a public/build folder)
# In this case, vite might output to `public/build` or similar. We copy the whole thing.
COPY --from=frontend-builder /app/public ./public

# Build the main harust server and artisan CLI
RUN cargo build --release --bin harust
RUN cargo build --release --bin artisan

# Stage 3: Production Runner
FROM debian:bookworm-slim AS runner
WORKDIR /app

RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*

# Copy binaries
COPY --from=rust-builder /app/target/release/harust /usr/local/bin/harust
COPY --from=rust-builder /app/target/release/artisan /usr/local/bin/artisan

# Copy runtime assets
COPY --from=rust-builder /app/lang ./lang
COPY --from=rust-builder /app/resources/views ./resources/views
COPY --from=rust-builder /app/public ./public

# Optionally copy .env for local testing (in production, use environment variables directly)
# COPY .env .env

EXPOSE 3000

# Run the server
CMD ["harust"]
