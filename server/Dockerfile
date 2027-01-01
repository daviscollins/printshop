# Compiles the server, then puts it in a small container with the programs that read orders.
# Pinned, so that a build matches the published image and downloads it. Move all three on for each release.

# Our code, with the same permissions whatever the computer unpacks files with. Docker goes by those too, and would
# otherwise compile everything instead of downloading it.
FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979 AS code
WORKDIR /server
COPY Cargo.toml Cargo.lock ./
COPY rules/Cargo.toml rules/Cargo.toml
COPY rules/src rules/src
COPY printshop/Cargo.toml printshop/Cargo.toml
COPY printshop/src printshop/src
RUN chmod -R u=rwX,go=rX .

FROM rust:1.101.0-slim-trixie@sha256:80ef3a39857119e38e07dec5b547e64e0834a0454a94786fd3b4addf82d18f97 AS build
WORKDIR /server
# The packages first, with nothing of ours, so that a change to our code doesn't compile them again
COPY --from=code /server/Cargo.toml /server/Cargo.lock ./
COPY --from=code /server/rules/Cargo.toml rules/
COPY --from=code /server/printshop/Cargo.toml printshop/
RUN mkdir rules/src printshop/src \
 && touch rules/src/lib.rs \
 && echo 'fn main() {}' > printshop/src/main.rs \
 && cargo build --release --locked \
 && rm -r rules/src printshop/src
COPY --from=code /server/rules/src rules/src
COPY --from=code /server/printshop/src printshop/src
# Copied files can be older than what was just built, and Cargo goes by that
RUN find rules/src printshop/src -name '*.rs' -exec touch {} + \
 && cargo build --release --locked

FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979
# tesseract reads order screenshots, pdftotext reads PDFs. Both run only inside this container.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates poppler-utils tesseract-ocr tzdata \
 && rm -rf /var/lib/apt/lists/*
COPY --from=build /server/target/release/printshop /usr/local/bin/printshop
# Each connection has a thread, and threads at the same time would each get a pool of memory that's kept afterwards
ENV MALLOC_ARENA_MAX=2
# Every save replaces its file in one step, so it can stop at any moment, and doesn't have to be asked first
STOPSIGNAL SIGKILL
CMD ["printshop", "serve"]
