FROM docker.io/rust:alpine AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock* ./
COPY src/ src/
RUN cargo build --release

FROM scratch
COPY --from=builder /app/target/release/aish /aish
CMD ["/aish"]
