# Rust conventions

Workspace lints enforce mechanical rules automatically. This guide records what lints already cover and the higher-level defaults they cannot check.

## Enforced by tooling

Do not duplicate compiler or Clippy rules in prose. The authoritative configuration lives in:

- `Cargo.toml` (`[workspace.lints]`): Rust and Clippy lints enforced via `just check`.
- `clippy.toml`: test-only relaxations (`unwrap`, `expect`, `panic`).
- `rust-toolchain.toml`: pinned stable toolchain (rejects `#![feature]`).

## Modeling & design defaults

- **Make illegal states unrepresentable**: prefer enums, state machines, and validated newtypes over loosely typed strings, booleans, or optional fields that must stay in sync.
- **Keep core logic pure and I/O at the edges**: put domain logic in library modules (`src/lib.rs`) and keep CLI/network/filesystem adapters thin so tests run fast without heavy mocking.
- **Clear error boundaries**: use structured typed errors in library modules; attach operational context at application boundaries and map failures cleanly to exit codes or responses.
- **Ownership order**: borrow first, take ownership when the callee must store or consume the value, use `Rc`/`Arc` only for genuine shared ownership, and clone last.
- **Simple abstractions**: use a trait for polymorphism or generic bounds; group related operations in a module when a trait is not needed. Prefer functions and generics over macros, and plain `for`/`while` loops when an iterator chain hurts readability.

## Applications vs. published libraries

- In private workspaces (`publish = false`), keep `match` expressions exhaustive and omit `#[non_exhaustive]` so the compiler catches every missing arm when adding variants.
- In published libraries (`publish = true`), document every public item with its contract (not a restatement of its signature) and add `#[non_exhaustive]` only where semver-compatible future extension is required.

## Crate splitting

Start with a single crate (`crates/app`). Split into multiple workspace crates only after clear architectural boundaries emerge or `cargo build --timings` shows a measurable compile-time win.
