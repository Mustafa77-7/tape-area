FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY Cargo.toml Cargo.lock LICENSE README.md ./
COPY src ./src
RUN cargo test --locked && cargo build --release --locked

FROM scratch
COPY --from=build /src/target/release/tape-area /tape-area
COPY --from=build /src/LICENSE /LICENSE
USER 65534:65534
ENTRYPOINT ["/tape-area"]
