#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
build_wait() {
    if [[ -f ../.agents/skills/process-inbox/scripts/workspace.py ]]; then
        python3 ../.agents/skills/process-inbox/scripts/workspace.py build-wait
    fi
}

build_wait
cargo test --locked --offline
build_wait
rustc --edition=2021 --crate-name=barnegram_desktop_core --crate-type=lib --emit=obj \
    -Cpanic=abort -Copt-level=2 -Ccodegen-units=1 -Crelocation-model=pic -Clto=off \
    src/lib.rs -o "$tmp/core.o"
build_wait
"${CXX:-c++}" -std=c++20 -Wall -Wextra -Werror -I. tests/parity.cpp "$tmp/core.o" -o "$tmp/parity"
"$tmp/parity"
