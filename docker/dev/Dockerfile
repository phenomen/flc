FROM oven/bun:1.4.0@sha256:5ff609364c049b54eb0ff560ec96319729a972078ef2c755d758f0c6ef89c2d6 AS bun
FROM rust:1.100.1-slim-trixie@sha256:ad7ede69a91f2774ba938f9beeb7971568f056854f269b7be7b27cfb4d72062e AS rust
FROM ubuntu:26.04@sha256:a8417def3fc37c2d8cf513fe69ef871d415a45a27847779fae461c5047710edd

# Match the upstream Linux CI's GTK 4 / CEF platform. No WebKitGTK or GUI bundler.
RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        build-essential ca-certificates curl git libgtk-4-dev pkg-config \
    && rm -rf /var/lib/apt/lists/*

# Required by the actual libcef.so DT_NEEDED entries when linking/running tests.
RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        libasound2t64 libatk-bridge2.0-0t64 libnss3 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=bun /usr/local/bin/bun /usr/local/bin/bun
COPY --from=rust /usr/local/cargo/bin/ /usr/local/cargo/bin/
COPY --from=rust /usr/local/rustup/ /usr/local/rustup/

ENV PATH="/usr/local/cargo/bin:${PATH}" \
    RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/home/dev/.cargo \
    CARGO_TARGET_DIR=/workspace/src-tauri/target \
    CARGO_BUILD_JOBS=4 \
    BUN_INSTALL_CACHE_DIR=/home/dev/.bun/install/cache

RUN rustup component add rustfmt clippy \
    && ln -s /usr/local/bin/bun /usr/local/bin/bunx \
    && groupadd --gid 10001 dev \
    && useradd --uid 10001 --gid dev --create-home --shell /bin/bash dev \
    && mkdir -p /workspace/node_modules /workspace/src-tauri/target \
        /workspace/.svelte-kit /workspace/src-tauri/gen \
        /home/dev/.bun/install/cache /home/dev/.cargo/registry /home/dev/.cargo/git \
    && chown -R dev:dev /workspace /home/dev

USER dev
WORKDIR /workspace
# Docker Desktop bind mounts have a host-owned UID. Trust only this workspace.
RUN git config --global --add safe.directory /workspace \
    && git config --global core.autocrlf input \
    && git config --global core.filemode false
CMD ["sleep", "infinity"]
