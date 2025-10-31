# Use Rust official image as build base
FROM rustlang/rust:nightly AS builder

# Install system dependencies
RUN apt-get update && apt-get install -y \
    libssl-dev \
    pkg-config \
    && rm -rf /var/lib/apt/lists/*

# Create app directory
WORKDIR /app

# Copy source code
COPY . .

# Set SQLX offline mode and build the application in release mode
ENV SQLX_OFFLINE=true
RUN cargo build --release

# Use Debian slim image for runtime
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Create app directory
WORKDIR /app

# Copy the binary from builder stage
COPY --from=builder /app/target/release/users ./users

# Expose port
EXPOSE 8080

# Run the application
CMD ["./users"]