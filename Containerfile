FROM docker.io/rust:alpine AS builder
WORKDIR /app
COPY main.rs .
RUN rustc -o aish main.rs

FROM scratch
COPY --from=builder /app/aish /aish
CMD ["/aish"]
