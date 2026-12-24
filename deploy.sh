#!/usr/bin/env bash
# ==============================================================================
# Cloudflare Serverless Deployment Build Pipeline Script (Pages & Workers)
# ==============================================================================
set -euo pipefail

echo "=== Initializing Cloudflare Serverless Build Pipeline ==="

# 1. Persistent Environment & PATH Setup
export NODE_ENV="production"
export NODE_VERSION="${NODE_VERSION:-24}"

if [ -d "/opt/buildhome" ]; then
    export CARGO_HOME="/opt/buildhome/.cargo"
    export RUSTUP_HOME="/opt/buildhome/.rustup"
else
    export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
    export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
fi

export PATH="$CARGO_HOME/bin:$HOME/.cargo/bin:/opt/buildhome/.cargo/bin:$PATH"
mkdir -p "$CARGO_HOME/bin"

SPODEIAN_GIT_TOKEN="${SPODEIAN_CORE_TOKEN:-${PRIVATE_READ_ACCESS:-${GH_PAT:-}}}"
if [ -n "$SPODEIAN_GIT_TOKEN" ]; then
    export CARGO_NET_GIT_FETCH_WITH_CLI=true
    export GIT_CONFIG_COUNT=1
    export GIT_CONFIG_KEY_0="url.https://x-access-token:${SPODEIAN_GIT_TOKEN}@github.com/.insteadOf"
    export GIT_CONFIG_VALUE_0="https://github.com/"
fi

if [ -f "$CARGO_HOME/env" ]; then
    . "$CARGO_HOME/env"
elif [ -f "$HOME/.cargo/env" ]; then
    . "$HOME/.cargo/env"
fi

# 2. Rust Toolchain & Target Verification (Resolves channel from rust-toolchain.toml)
RUST_TOOLCHAIN="stable"
if [ -f "rust-toolchain.toml" ]; then
    DETECTED_CHANNEL=$(grep -E '^\s*channel\s*=' rust-toolchain.toml | head -n 1 | cut -d '"' -f 2 | tr -d ' ' || true)
    if [ -n "$DETECTED_CHANNEL" ]; then
        RUST_TOOLCHAIN="$DETECTED_CHANNEL"
        echo "Detected Rust toolchain from rust-toolchain.toml: $RUST_TOOLCHAIN"
    fi
fi

if ! command -v rustup &> /dev/null && [ ! -f "$CARGO_HOME/bin/rustup" ]; then
    echo "Rust compiler not detected. Installing Rust ($RUST_TOOLCHAIN) toolchain..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain "$RUST_TOOLCHAIN" --target wasm32-unknown-unknown
    if [ -f "$CARGO_HOME/env" ]; then
        . "$CARGO_HOME/env"
    fi
else
    echo "Rust toolchain detected: $(rustc --version || echo 'Active')"
    if command -v rustup &> /dev/null; then
        rustup toolchain install "$RUST_TOOLCHAIN" --profile minimal --target wasm32-unknown-unknown 2>/dev/null || true
        rustup default "$RUST_TOOLCHAIN" 2>/dev/null || true
        rustup target add wasm32-unknown-unknown 2>/dev/null || true
    elif [ -f "$CARGO_HOME/bin/rustup" ]; then
        "$CARGO_HOME/bin/rustup" target add wasm32-unknown-unknown 2>/dev/null || true
    fi
fi

# 3. Trunk Asset Bundler (Check Cache & Validate Execution)
TRUNK_BIN=""
if command -v trunk &> /dev/null && trunk --version &> /dev/null; then
    TRUNK_BIN="trunk"
    echo "Cached Trunk binary detected: $(trunk --version)"
elif [ -x "$CARGO_HOME/bin/trunk" ] && "$CARGO_HOME/bin/trunk" --version &> /dev/null; then
    TRUNK_BIN="$CARGO_HOME/bin/trunk"
    echo "Cached Trunk binary detected: $("$TRUNK_BIN" --version)"
else
    echo "Downloading and caching latest Trunk asset bundler..."
    wget -qO- https://github.com/trunk-rs/trunk/releases/latest/download/trunk-x86_64-unknown-linux-gnu.tar.gz | tar -xzf - -C "$CARGO_HOME/bin"
    chmod +x "$CARGO_HOME/bin/trunk"
    TRUNK_BIN="$CARGO_HOME/bin/trunk"
    echo "Trunk installed: $("$TRUNK_BIN" --version)"
fi

# 4. worker-build, for the API Worker
if [ -d crates/api ] && ! command -v worker-build &> /dev/null; then
    cargo install worker-build --version 0.9.0 --locked
fi

# 5. Build. SITE_ENV is preview or production; dist/public is the site.
SITE_ENV="${SITE_ENV:-production}"
if [ -f wrangler.toml ] && [ ! -x e2e/node_modules/.bin/wrangler ]; then
    npm ci --prefix e2e
fi
export PATH="$PWD/e2e/node_modules/.bin:$PATH"

# 6. Deploy when asked (`deploy` builds first, then checks the result answers).
if [ -d crates/xtask ]; then
    if [ "${CLOUDFLARE_WORKER_DEPLOY:-false}" = "true" ]; then
        cargo xtask deploy --env "$SITE_ENV"
    else
        cargo xtask build --env "$SITE_ENV"
    fi
else
    bash scripts/build.sh "$SITE_ENV"
    if [ "${CLOUDFLARE_WORKER_DEPLOY:-false}" = "true" ]; then
        # `production` is wrangler.toml's top level.
        if [ "$SITE_ENV" = production ]; then wrangler deploy; else wrangler deploy --env "$SITE_ENV"; fi
    fi
fi
