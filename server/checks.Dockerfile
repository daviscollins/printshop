# What check.sh runs in: Rust as in Dockerfile, and the tools that only checking needs
ARG RUST
FROM ${RUST}
RUN rustup component add clippy rustfmt \
 && rustup target add wasm32-unknown-unknown \
 && cargo install --locked cargo-audit@0.23.0 \
 && rm -rf "$CARGO_HOME/registry"
