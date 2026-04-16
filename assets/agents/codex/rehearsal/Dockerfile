FROM rust:1.95-bookworm

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        bash \
        build-essential \
        bubblewrap \
        ca-certificates \
        curl \
        git \
        libssl-dev \
        nodejs \
        npm \
        pkg-config \
        python3 \
        ripgrep \
    && npm install -g @openai/codex \
    && useradd -m -u 1000 codex \
    && mkdir -p /work \
    && chown -R codex:codex /work /home/codex \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /work
USER codex
