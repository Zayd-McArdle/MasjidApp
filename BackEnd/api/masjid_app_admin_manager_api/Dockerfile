# Stage 1: Build
FROM rust:latest@sha256:825e59cabe06ced99029c86586ef92dc2635d0165008d78f5abc96641a9ec33c AS builder

# 1. First copy the library
WORKDIR /lib
COPY masjid_app_api_library/Cargo.toml .
COPY masjid_app_api_library/Cargo.lock .
COPY masjid_app_api_library/src ./src

# 2. Then copy the main app
WORKDIR /app
COPY masjid_app_admin_manager_api/Cargo.toml .
COPY masjid_app_admin_manager_api/Cargo.lock .
COPY masjid_app_admin_manager_api/src ./src

# 3. Update the library path in Cargo.toml
RUN sed -i 's|path = ".*masjid_app_api_library"|path = "/lib"|' Cargo.toml

# 4. Build the release
RUN cargo build --release

# Verify the binary exists
RUN ls -la /app/target/release/

# Stage 2: Runtime
FROM debian:stable-slim@sha256:cca278b81870b7181a348383880667206bd348c46de2d4aca3db9eb0ca94f873
RUN apt-get update && apt-get install -y libssl3
COPY --from=builder /app/target/release/masjid_app_admin_manager_api /usr/local/bin/
EXPOSE 3000
CMD ["/usr/local/bin/masjid_app_admin_manager_api"]