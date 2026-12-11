FROM rust:latest

# Create rust user
RUN groupadd rust && useradd -g rust rust

WORKDIR /app

COPY . .

# Syntax definitions are stored in a Git submodule and must be present at build time.
RUN test -f syntaxes/Packages/README.md || \
    (echo "ERROR: Git submodules are missing. Run 'git submodule update --init --recursive' before building." >&2; exit 1)

# Cannot access db, so compile-time checks are disabled
ENV SQLX_OFFLINE=true
# Optimization: https://stackoverflow.com/a/60590697/10508498
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo install --path .

USER rust

CMD ["app"]
