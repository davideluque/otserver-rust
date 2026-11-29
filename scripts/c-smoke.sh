#!/usr/bin/env bash
# Checks that include/otserver.h is valid C and matches the built library.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release -p otserver-ffi
mkdir -p target/c
"${CC:-cc}" -std=c11 -Wall -Wextra -Werror -pedantic -Iinclude \
  tests/c/smoke.c target/release/libotserver_ffi.a \
  -lpthread -ldl -lm -o target/c/smoke
target/c/smoke
