# Cross-compiles the application from Linux to Windows (x86_64-pc-windows-gnu).
FROM docker.io/library/rust:1.100.1-slim-trixie

RUN apt-get update \
 && apt-get install -y --no-install-recommends gcc-mingw-w64-x86-64 \
 && rm -rf /var/lib/apt/lists/*

RUN rustup target add x86_64-pc-windows-gnu

WORKDIR /work
