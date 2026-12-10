# Architecture

Keep this document short and current. Update it whenever module boundaries, dependency direction, or core invariants change.

## Overview

Single-crate starter workspace under `crates/app`. Split additional crates under `crates/` only when clear domain boundaries or build-time measurements (`cargo build --timings`) justify it.

## Module boundaries & dependency direction

- Core domain logic lives in `src/lib.rs` (and submodules) with no direct dependency on process exit codes or stdout/stderr printing.
- Binary entrypoints (`src/main.rs`, when present) stay thin: parse arguments/config, call library functions, format output, and map errors to `ExitCode`.

## Core invariants

- All workspace crates inherit `[workspace.lints]` (`unsafe_code = "forbid"`, no `unwrap`/`expect`/`panic` outside tests).
- Shared external dependencies are version-pinned in root `[workspace.dependencies]`.

## Architecture decisions (ADR)

| Date | Decision | Rationale |
| :--- | :--- | :--- |
| _YYYY-MM-DD_ | _Record significant trade-offs here._ | _Why this option was chosen over alternatives._ |
