check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo nextest run --no-tests=pass
    cargo deny check
