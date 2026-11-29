# Testing

Every piece of the server comes with tests of the kinds below. `./scripts/check.sh`
runs all of them, in the order CI does.

## The kinds of test

| Kind | Where | What it is for |
| --- | --- | --- |
| Unit | `#[cfg(test)] mod tests` at the bottom of a source file | One function or type, including its edge cases. Fast and next to the code. |
| Scenario | `crates/<name>/tests/scenarios.rs` | One situation a player could see, written with a map drawn as text. This is where a bug report becomes a test. |
| Property | `crates/<name>/tests/properties.rs` | Something that must hold for every input, checked on random ones and compared with a slow reference answer. |
| Boundary | `crates/ffi/tests/boundary.rs` | Each C entry point gives the same answer as the Rust function it wraps and never writes outside its buffer. |
| C interface | `tests/c/smoke.c` | `include/otserver.h` is valid strict C and matches the built library. |
| Parity | `tests/parity/<piece>_<version>.cpp` | The library returns exactly what the C++ code it replaces returns. |

## Shared helpers: `crates/testkit`

Tests should read like the situation they describe. `otserver-testkit` is a
dev-dependency with the pieces that make that possible:

- `Map::parse` reads a map from a picture: `.` free, `#` blocked, `S` the
  walker, `D` the destination, `1` to `9` an extra cost of ten times the digit.
- `routes::assert_valid` checks that a route can really be walked and ends at
  the destination. When it fails it prints the map with the route drawn on it.
- `routes::cost` and `routes::render` for assertions and failure messages.
- `oracle::cheapest_cost` is plain Dijkstra: too slow for a server, simple
  enough to trust. Property tests compare the real search with it.
- `strategies::map` generates random maps for property tests.

A scenario test looks like this:

```rust
#[test]
fn goes_around_a_wall_through_the_only_gap() {
    let map = Map::parse(
        "
        S.#.D
        ..#..
        ..#..
        .....
        ",
    );
    let steps = route(&map).expect("there is a way around");
    routes::assert_valid(&map, &steps);
}
```

Use the testkit from files under `tests/`, not from unit tests inside `src/`.

## Property tests

They use [`proptest`](https://docs.rs/proptest). When one fails, proptest
shrinks the input to the smallest failing case, prints it, and saves it in a
`proptest-regressions` folder next to the test. **Commit that file.** It makes
every later run replay the case first, so a fixed bug stays fixed.

## Parity checks

A parity check is a standalone C++ program in `tests/parity`. It contains a
transcription of the C++ code being replaced, runs it and the library on the
same random inputs, and exits non-zero when they differ. `scripts/parity.sh`
builds and runs every `.cpp` file in that folder, so adding a file is enough.

Name the file for the piece and the protocol version whose behaviour it pins,
for example `path_7_6.cpp`.

## Known gaps

A test for behaviour that is wrong today and tracked in an issue is added with
`#[ignore = "known gap: …, see issue #N"]`. It documents the gap, and whoever
fixes the issue removes the attribute. Do not use `#[ignore]` for anything else.

## What a new piece needs

1. Unit tests beside the code.
2. `tests/scenarios.rs` with the situations that matter, using the testkit.
   Add helpers to the testkit when a test would otherwise build its input by hand.
3. `tests/properties.rs` when there is something that must always hold. If a
   slow, obviously correct version is easy to write, put it in
   `testkit::oracle` and compare with it.
4. For each new C entry point: a case in `crates/ffi/tests/boundary.rs`, a call
   in `tests/c/smoke.c`, and the declaration in `include/otserver.h`.
5. If it replaces C++ code: a parity check in `tests/parity`.

Before trusting a new test, break the code on purpose and see the test fail.

## Running

```
./scripts/check.sh                              # everything CI runs
cargo test --workspace                          # all Rust tests
cargo test -p otserver-pathfinding --test scenarios
cargo test --workspace -- --ignored             # the known gaps
./scripts/c-smoke.sh
./scripts/parity.sh
```
