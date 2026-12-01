# Show available recipes
help:
    just --list

# Format code
fmt:
    cargo fmt --all

# Check formatting and run clippy
lint:
    cargo fmt --all --check || (echo "Run 'just fmt' to fix formatting!" && exit 1)
    cmp README.md crates/teloxide/README.md
    cargo clippy --workspace --locked --all-targets --features "full,nightly"

# Run tests
test:
    cargo test --workspace --locked --tests --features "full,nightly"
    cargo test --workspace --locked --doc --features "full,nightly"

# Test documentation
docs:
    cargo docs

# Run the CI checks locally; see CONTRIBUTING.md for service and tool setup.
ci:
    #!/usr/bin/env bash
    set -euo pipefail
    export RUSTFLAGS="--cfg CI_REDIS --cfg CI_POSTGRES -Dwarnings"
    export RUSTDOCFLAGS="--cfg docsrs -Dwarnings"
    export CARGO_INCREMENTAL=0 RUST_BACKTRACE=short CI=1
    just lint
    just test
    just docs
    for toolchain in stable beta 1.94.0; do
        cargo +"$toolchain" test --workspace --locked --tests --features "full"
        if [[ "$toolchain" != 1.94.0 ]]; then
            cargo +"$toolchain" test --workspace --locked --doc --features "full"
        fi
    done
    cargo +stable check --workspace --locked --examples --features "full"
    cargo +stable check --workspace --locked --no-default-features
    for feature in sqlite-storage-nativetls sqlite-storage-rustls postgres-storage-nativetls postgres-storage-rustls redis-storage; do
        cargo +stable check --locked -p teloxide-fork --tests --no-default-features --features "$feature,cbor-serializer,bincode-serializer"
    done
    cargo +stable audit

# Same as 'just ci' but in clean environment
clean_ci:
    cargo clean
    just ci
