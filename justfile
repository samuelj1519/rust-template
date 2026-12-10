set windows-shell := ["cmd.exe", "/c"]

# List available recipes.
default:
    @just --list

# Format maintainer test code.
fmt:
    cargo fmt --all

# Fast check for the template contract suite.
check:
    cargo fmt --all --check
    cargo clippy --all-targets --all-features --locked -- -D warnings

# Run template generation contract tests (requires cargo-generate and cargo-deny).
test:
    cargo test --all-targets --all-features --locked

# Full local verification matching CI.
ci: check test
