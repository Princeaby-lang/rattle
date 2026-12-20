# Rattle only runs on x86-64 Linux with AVX2. On Apple Silicon, Docker Desktop
# runs this image under Rosetta, which provides AVX2 (but not AVX-512, which
# Rattle only uses when a program opts in).
FROM --platform=linux/amd64 ubuntu:24.04

ARG BAZELISK_VERSION=v1.31.0
ARG USERNAME=dev

ENV DEBIAN_FRONTEND=noninteractive \
    LANG=C.UTF-8 \
    RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH \
    RATTLE_HOME=/opt/rattle

# Rattle's README asks for gcc, Bash 4.4+, GNU coreutils 8.31+, network access,
# rustup and Bazelisk installed as `bazel`.
RUN apt-get update && apt-get install -y --no-install-recommends \
        bash ca-certificates coreutils curl gawk gcc g++ git binutils \
        python3 unzip zip xz-utils less sudo \
    && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL -o /usr/local/bin/bazel \
        "https://github.com/bazelbuild/bazelisk/releases/download/${BAZELISK_VERSION}/bazelisk-linux-amd64" \
    && chmod +x /usr/local/bin/bazel

# rustup only: AnTT's rust-toolchain.toml pins the nightly it needs, and rustup
# fetches it on first use into RUSTUP_HOME (kept in a volume).
RUN curl -fsSL https://sh.rustup.rs | sh -s -- -y --no-modify-path --profile minimal --default-toolchain none

# Ubuntu 24.04 ships a default `ubuntu` user at uid 1000; replace it with ours.
RUN userdel -r ubuntu 2>/dev/null || true \
    && useradd -m -s /bin/bash -u 1000 "$USERNAME" \
    && echo "$USERNAME ALL=(ALL) NOPASSWD:ALL" > /etc/sudoers.d/$USERNAME \
    && mkdir -p /opt/rattle "/home/$USERNAME/.cache/bazel" \
    && chown -R "$USERNAME:$USERNAME" /opt/rattle "/home/$USERNAME/.cache" "$RUSTUP_HOME" "$CARGO_HOME"

USER $USERNAME
WORKDIR /workspaces
