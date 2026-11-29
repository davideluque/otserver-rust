#!/usr/bin/env bash
# Everything CI runs, in the same order. Run this before opening a pull request.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./scripts/c-smoke.sh
./scripts/parity.sh
echo "all checks passed"
