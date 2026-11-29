# CLAUDE.md

## Project

An Open Tibia server in Rust, built piece by piece. Each piece is a library
crate that an existing C++ server can link today (through `crates/ffi`) and
that the all-Rust server in `apps/game-server` will use directly later.

## Conventions

- **Generic names.** Nothing is named after a particular server distribution.
  Crates are `otserver-*`, exported C symbols are `otserver_*`.
- **The current way has no special name.** Write for current stable Rust
  (edition 2024) and for how the game should work, not for how an old server
  happened to do it. The default function, type or constant carries no
  qualifier such as `modern`: it is `find_path`, not `find_path_modern`.
  Only the exceptions are named, as the next rule says.
- **Version-specific behaviour is named for its version.** If something exists
  only to match one protocol version, it gets its own small function, constant
  or module with the version in its name (`tibia_7_6`, `_7_6`), and a comment
  saying what differs and why. No unnamed `if version == …` branches inside
  general code. The first supported version is 7.6.
- **`unsafe` lives in `crates/ffi` only.** Every other crate is safe Rust; the
  workspace denies `unsafe_code`.
- **The C boundary carries integers and byte buffers.** The caller owns every
  buffer and nothing is kept after a call returns. When a signature changes,
  update `include/otserver.h` and raise `OTSERVER_ABI_VERSION` in both places.
- **Library crates know nothing about each other's servers.** No tiles,
  creatures, sockets or database types in `crates/pathfinding` and the like:
  the caller passes plain data in and gets plain data out.
- **A replacement proves it matches before it replaces.** A piece that takes
  over from C++ code comes with a check in `tests/parity` against a
  transcription of that code.

## Before opening a pull request

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./scripts/parity.sh
```
