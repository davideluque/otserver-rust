#!/usr/bin/env bash
# Builds the C library and runs every parity check in tests/parity against it.
# Each .cpp file there is a standalone program that exits non-zero when the
# library and the C++ reference disagree.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release -p otserver-ffi
mkdir -p target/parity
for source in tests/parity/*.cpp; do
  name="$(basename "$source" .cpp)"
  echo "parity: $name"
  "${CXX:-g++}" -O2 -std=c++14 -Wall -Wextra -Iinclude \
    "$source" target/release/libotserver_ffi.a \
    -lpthread -ldl -o "target/parity/$name"
  "target/parity/$name"
done
