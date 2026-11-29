# otserver-rust

An Open Tibia server in Rust, built piece by piece.

Rewriting a whole server at once is a long road with nothing playable on the
way. This repository takes the other route: each part of the server is a small
Rust library that an existing C++ server can link and call today. Parts move
over one at a time while the game stays playable, and the same libraries are
what the all-Rust server in `apps/game-server` will be made of.

The first supported protocol version is Tibia 7.6.

## Layout

| Path | What it is |
| --- | --- |
| `crates/pathfinding` | Walking route search on a grid of walk costs. Safe Rust, no server types. |
| `crates/ffi` | The C interface to the crates above, built as `libotserver_ffi.a`. The only crate with `unsafe`. |
| `include/otserver.h` | The same interface declared for C and C++. |
| `crates/testkit` | Shared test helpers: maps drawn as text, route checks, a slow reference answer. |
| `tests/parity` | C++ transcriptions of the code being replaced, compared with the Rust result. |
| `tests/c` | A strict C program that checks the header against the library. |
| `apps/game-server` | The future all-Rust server. |

## Using it from a C++ server

The code does not have to live in the server's repository. The server's build
fetches this repository at a pinned commit, builds one static library, and
links it.

In the server's Docker build:

```dockerfile
ARG OTSERVER_RUST_REF=<commit>
RUN git clone https://github.com/davideluque/otserver-rust /opt/otserver-rust \
 && git -C /opt/otserver-rust checkout "$OTSERVER_RUST_REF" \
 && cargo build --release -p otserver-ffi --manifest-path /opt/otserver-rust/Cargo.toml
```

In the server's build file:

```
CPPFLAGS += -I/opt/otserver-rust/include
LDADD    += /opt/otserver-rust/target/release/libotserver_ffi.a -lpthread -ldl
```

Pinning a commit means the server only changes when its own repository says
so. For local work on both at once, mount a checkout over `/opt/otserver-rust`.

At startup the server should compare `otserver_abi_version()` with the
`OTSERVER_ABI_VERSION` it was compiled against and refuse to run on a mismatch.

## What is here so far: route search

`otserver_find_path` takes a snapshot of the walk costs around a creature and
returns the directions to walk:

```c
uint8_t steps[128];
int32_t count = otserver_find_path(cells, width, height,
                                   from_x, from_y, to_x, to_y,
                                   steps, sizeof(steps));
```

`cells` holds one byte per position, row by row: 255 is blocked, any other
value is the extra cost of entering. The server fills it from its own map, so
the library never sees a tile or a creature.

There are two entry points:

- `otserver_find_path` searches until the grid is exhausted.
- `otserver_find_path_7_6` applies the limits of the Tibia 7.6 server (100
  expanded positions, 512 discovered), so it returns exactly the routes that
  server returns, including "no route" where that server gives up early.

`tests/parity/path_7_6.cpp` checks the second one against a transcription of
the 7.6 server's algorithm on 20,000 random maps.

## Replacing a C++ function safely

1. Keep the old function. Add the Rust-backed one beside it.
2. Run both, use the old answer, and log every disagreement.
3. When the log stays quiet through normal play, use the Rust answer.
4. Delete the old function.

## Development

```
./scripts/check.sh
```

runs everything CI runs: format, lint, the Rust tests, the C interface check
and the parity checks. [`docs/testing.md`](docs/testing.md) describes the kinds
of test and what a new piece needs. Conventions are in [`CLAUDE.md`](CLAUDE.md).
