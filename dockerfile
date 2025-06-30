FROM rust:latest AS builder

WORKDIR /app

COPY . .

RUN cargo build --release

EXPOSE 3001
CMD ["./target/release/app"]
