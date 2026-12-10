# Template maintainer guide

## Repository map

- `template/`: single source of truth for generated Rust workspaces. Edit template files here only.
- `tests/template_generation.rs`: integration contract suite rendering `template/` in both default (`bin`) and `--lib` modes.
- `justfile`: canonical check and test commands.

## Verification

- Fast check: `just check`
- Full contract suite (requires `cargo-generate >= 0.26.0` and `cargo-deny`): `just ci`
- Without `just`, run the exact `cargo` commands listed in `justfile`.

## Hard invariants

- Never duplicate `template/` files at the repository root.
- Keep `template/` free of maintainer-only files, secrets, or root workspace exclusions.
- Verify both default (`bin`) and `--lib` generations whenever changing `template/`.
- Keep `tests/template_generation.rs` isolated using temporary source and target directories, and clean up temporary files on drop.
