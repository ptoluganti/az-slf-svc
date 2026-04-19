# Rust as the base image
FROM rust:1.82.0 as builder

# Set the working directory inside the container
WORKDIR /usr/src/app

# 2. Copy our manifests
COPY ./Cargo.lock ./Cargo.lock
COPY ./Cargo.toml ./Cargo.toml

# 3. Build only the dependencies to cache them
RUN cargo build --release

# 4. Now that the dependency is built, copy your source code
COPY ./src ./src

# 5. Build for release.
RUN cargo build --release

FROM debian:stable-slim

# Set the working directory
WORKDIR /usr/src/app

# Copy the built binary from the previous stage
COPY --from=builder /usr/src/app/target/release/app ./

# Command to run the application
CMD ["./app"]

