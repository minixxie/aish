FROM docker.io/rust:alpine AS builder
WORKDIR /app

# cache dependencies
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && \
    cargo build --release 2>/dev/null; true

# real build
COPY src/ src/
RUN rm -rf target/release/.fingerprint/ target/release/aish* target/release/deps/aish* && \
    cargo build --release

FROM scratch
COPY --from=builder /app/target/release/aish /aish
CMD ["/aish"]
