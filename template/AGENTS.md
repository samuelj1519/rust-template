# Agent guide

## Repository map

- `Cargo.toml`: workspace root, shared package metadata, `[workspace.dependencies]`, and workspace lints.
- `crates/app/`: starter crate (`src/lib.rs` core logic; `src/main.rs` thin CLI entrypoint when generated as an app).
- `justfile`: canonical task entrypoint shared by developers, agents, and CI.
- `docs/architecture.md`: module boundaries, dependency direction, invariants, and architecture decisions.
- `docs/rust-conventions.md`: Rust idioms and modeling defaults beyond what Clippy enforces.

## Verification

- Fast inner loop while editing: `just check`
- Required before finishing any change: `just ci`
- Dependency/license audit (when `Cargo.toml` or `Cargo.lock` changes): `just deny`
- If `just` is unavailable, run the exact `cargo` commands listed in `justfile`.

## Hard invariants

- Every workspace crate must inherit workspace lints via `[lints] workspace = true`.
- Declare shared external dependencies in root `[workspace.dependencies]` and keep `Cargo.lock` updated.
- Do not weaken `[workspace.lints]` or add `#[allow(...)]` without a concrete `reason = "..."`.
- Keep business logic in library modules so it stays testable without spawning subprocesses; keep binaries thin.
- Do not edit `deny.toml` license allowlists or disable safety/CI gates without explicit user approval.

## Further reading (load on demand)

- Read `docs/architecture.md` before adding crates or changing module boundaries.
- Read `docs/rust-conventions.md` for ownership, error boundary, and domain modeling conventions.
