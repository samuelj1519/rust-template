# rust-template

An MIT-licensed Rust workspace template designed for clean Rust engineering and AI-assisted (Model + Harness) workflows.

## Create a new project

Requires [`cargo-generate`](https://github.com/cargo-generate/cargo-generate) (`>= 0.26.0`):

```bash
# Default: application workspace (crates/app with lib.rs + thin CLI main.rs, publish = false)
cargo generate --git https://github.com/samuelj1519/rust-template template --name my-app --no-workspace

# Publishable library workspace (crates/app with lib.rs only, publish = true, missing_docs = "warn")
cargo generate --git https://github.com/samuelj1519/rust-template template --name my-lib --no-workspace --lib
```

Or from a local checkout:

```bash
cargo generate --path ./template --name my-app --no-workspace
```

## What is included

- **Workspace-first layout**: Edition 2024, Resolver 3, `[workspace.dependencies]`, and compiler-enforced `[workspace.lints]` (`unsafe_code = "forbid"`, strict Clippy, tests allowed to use `unwrap`/`expect`/`panic`).
- **Single-entrypoint tasks**: `justfile` with `just check` (fast inner loop), `just test`, `just ci`, and `just deny`, shared across local development, coding agents, and CI.
- **Minimal CI & supply-chain security**: Cross-platform `just ci`, `cargo-deny` audit, workspace lint-inheritance check, and `dependabot.yml`.
- **AI-ready documentation**: Lean `AGENTS.md`, `docs/architecture.md` skeleton, and `docs/rust-conventions.md`.

## Maintaining this template

`template/` is the single source of truth for generated projects. The repository root contains only the template contract test suite (`tests/template_generation.rs`).

Run the contract suite (requires `cargo-generate >= 0.26.0` and `cargo-deny`):

```bash
just ci
```

Or without `just`:

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-targets --all-features --locked
```

## License

[MIT](LICENSE).
