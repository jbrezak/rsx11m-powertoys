#!/bin/sh
# run.sh - the stackrs host differential (handoff R5 second half):
# replays vectors.txt through the C oracle (src/tetris game.c +
# keys.c, built the doc/stacklight-build.md host-check way: C89,
# pedantic, warnings as errors, address + undefined sanitizers) and
# through the native Rust logic tier (the crate's logic sources
# compiled natively by logic_host.rs), then diffs the two traces.
# Pass = the native rules are behaviourally identical to the C
# modules on every vector - bag order, moves, collision, rotation
# kicks, line clears, top-out, and the fragmented key packets.
#
# Two more differentials follow: the ReGIS writer (regis.c vs
# regis.rs, R6a) and the options parse/choose (stackpp's options.cpp
# vs stackrs's options.rs, Phase 4 - options_oracle.cpp /
# options_host.rs / options_vectors.txt).
set -e

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
build="$here/build"
mkdir -p "$build"

# the C oracle (game.c/keys.c are the shared modules under test;
# oracle.c only parses vectors and prints state)
clang -std=c89 -pedantic -Wall -Wextra -Werror \
    -fsanitize=address,undefined \
    -I "$root/src/tetris" \
    "$root/src/tetris/game.c" "$root/src/tetris/keys.c" \
    "$here/oracle.c" -o "$build/oracle"

# the Rust logic tier: ptr/game/keys (+ display/scene for the smoke)
# in natively; overflow checks off - the rules wrap u32 exactly as
# C's unsigned long does (game.rs carries the contract)
rustc -Coverflow-checks=off "$here/logic_host.rs" -o "$build/logic_host"

# replay both and diff stdout (the scene smoke's PASS line goes to
# stderr; the C oracle has no scene counterpart).  UBSan halts on
# error so a UB report fails the run instead of leaking into the
# trace.
UBSAN_OPTIONS=halt_on_error=1 "$build/oracle" "$here/vectors.txt" \
    > "$build/oracle.trace"
"$build/logic_host" "$here/vectors.txt" > "$build/rust.trace"

if diff -u "$build/oracle.trace" "$build/rust.trace" > "$build/diff.txt"; then
    echo "stackrs differential PASS ($(wc -l < "$build/oracle.trace" | tr -d ' ') trace lines)"
else
    echo "stackrs differential FAIL:"
    cat "$build/diff.txt"
    exit 1
fi

# --- the ReGIS writer differential (R6a) ---
# regis.c is the oracle, src/stackrs/src/regis.rs the native port; the
# same draw script (regis_oracle.c / regis_host.rs) replays through
# each and the byte traces are diffed.  Pass = the native writer is
# byte-identical to the C oracle on every operation.
clang -std=c89 -pedantic -Wall -Wextra -Werror \
    -fsanitize=address,undefined \
    -I "$root/src/tetris" \
    "$root/src/tetris/regis.c" \
    "$here/regis_oracle.c" -o "$build/regis_oracle"

rustc -Coverflow-checks=off "$here/regis_host.rs" -o "$build/regis_host"

UBSAN_OPTIONS=halt_on_error=1 "$build/regis_oracle" \
    > "$build/regis_oracle.trace"
"$build/regis_host" > "$build/regis_host.trace"

if diff -u "$build/regis_oracle.trace" "$build/regis_host.trace" \
        > "$build/regis_diff.txt"; then
    echo "stackrs regis differential PASS ($(wc -l < "$build/regis_oracle.trace" | tr -d ' ') trace lines)"
else
    echo "stackrs regis differential FAIL:"
    cat "$build/regis_diff.txt"
    exit 1
fi

# --- the options differential (Phase 4) ---
# options.cpp is the oracle (src/stackpp, the C++ original the Rust
# port mirrors); options_oracle.cpp replays options_vectors.txt through
# it and options_host.rs replays the vectors through
# src/stackrs/src/options.rs natively; the traces are diffed.  Pass =
# the port is behaviourally identical to the C++ original on every
# vector - backend, error, bad, choice, reason - with the one documented
# deviation (R6b: /X11 parses for parity but choose() refuses it in
# this task) encoded in the oracle harness, not in the port.
clang++ -std=c++98 -pedantic -Wall -Wextra -Werror \
    -fsanitize=address,undefined \
    -I "$root/src/stackpp" \
    "$root/src/stackpp/options.cpp" \
    "$here/options_oracle.cpp" -o "$build/options_oracle"

rustc -Coverflow-checks=off "$here/options_host.rs" -o "$build/options_host"

UBSAN_OPTIONS=halt_on_error=1 "$build/options_oracle" \
    "$here/options_vectors.txt" > "$build/options_oracle.trace"
"$build/options_host" "$here/options_vectors.txt" \
    > "$build/options_host.trace"

if diff -u "$build/options_oracle.trace" "$build/options_host.trace" \
        > "$build/options_diff.txt"; then
    echo "stackrs options differential PASS ($(wc -l < "$build/options_oracle.trace" | tr -d ' ') trace lines)"
else
    echo "stackrs options differential FAIL:"
    cat "$build/options_diff.txt"
    exit 1
fi
