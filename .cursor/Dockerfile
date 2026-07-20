# Cloud Agent base image for AgentOS (Rust + Python runtime).
# Do not COPY the project; Cursor checks out the repo itself.
FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive \
    RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:/home/ubuntu/.local/bin:$PATH \
    LANG=C.UTF-8

RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    ca-certificates \
    curl \
    git \
    pkg-config \
    libssl-dev \
    python3 \
    python3-pip \
    python3-venv \
    sudo \
    && rm -rf /var/lib/apt/lists/*

# Rust stable (edition2024 crates require recent cargo)
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --default-toolchain stable \
    && rustc --version && cargo --version \
    && chmod -R a+rwX /usr/local/rustup /usr/local/cargo

# ubuntu user exists on Ubuntu 24.04 images (UID 1000)
USER ubuntu
WORKDIR /home/ubuntu
