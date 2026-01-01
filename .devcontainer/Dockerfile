# Rust Development Container
# Based on official Rust image with additional development tools

FROM rust:1.75-bookworm

# Install essential development tools
RUN apt-get update && apt-get install -y \
    git \
    curl \
    wget \
    build-essential \
    pkg-config \
    libssl-dev \
    lldb \
    && rm -rf /var/lib/apt/lists/*

# Install Rust components for development
RUN rustup component add \
    rustfmt \
    clippy \
    rust-src \
    rust-analyzer

# Install useful cargo tools
RUN cargo install \
    cargo-watch \
    cargo-edit \
    cargo-outdated \
    cargo-audit

# Create non-root user for development
ARG USERNAME=vscode
ARG USER_UID=1000
ARG USER_GID=$USER_UID

RUN groupadd --gid $USER_GID $USERNAME \
    && useradd --uid $USER_UID --gid $USER_GID -m $USERNAME \
    && apt-get update \
    && apt-get install -y sudo \
    && echo $USERNAME ALL=\(root\) NOPASSWD:ALL > /etc/sudoers.d/$USERNAME \
    && chmod 0440 /etc/sudoers.d/$USERNAME \
    && rm -rf /var/lib/apt/lists/*

# Set the default user
USER $USERNAME

# Set working directory
WORKDIR /workspace

# Keep container running
CMD ["sleep", "infinity"]
