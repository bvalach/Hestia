FROM mcr.microsoft.com/devcontainers/rust:1-bookworm

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
      build-essential \
      curl \
      git \
      libwebkit2gtk-4.1-dev \
      libayatana-appindicator3-dev \
      librsvg2-dev \
      libsoup-3.0-dev \
      libjavascriptcoregtk-4.1-dev \
      pkg-config \
      nodejs \
      npm \
    && rm -rf /var/lib/apt/lists/*

RUN npm install -g corepack \
    && corepack enable
