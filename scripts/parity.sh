#!/usr/bin/env bash
# Builds the C library and checks it against the C++ reference in tests/parity.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release -p otserver-ffi
mkdir -p target/parity
"${CXX:-g++}" -O2 -std=c++14 -Wall -Wextra -Iinclude \
  tests/parity/path_7_6.cpp target/release/libotserver_ffi.a \
  -lpthread -ldl -o target/parity/path_7_6
target/parity/path_7_6
