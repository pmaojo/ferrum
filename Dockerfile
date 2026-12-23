FROM rust:1-slim AS build
WORKDIR /src
COPY . .
RUN cargo build --release -p ferrum-cli

FROM debian:stable-slim
COPY --from=build /src/target/release/ferrum /usr/local/bin/ferrum
WORKDIR /workspace
ENTRYPOINT ["ferrum"]
