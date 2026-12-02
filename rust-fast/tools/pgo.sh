#!/bin/sh
# Profile-guided build of the release binaries.
#   1. build instrumented binaries, 2. run a representative workload (exact mode and
#   parallel mode, a young and an evolved world), 3. merge the profiles with llvm-profdata,
#   4. rebuild with -Cprofile-use.
# Needs: rustup component add llvm-tools
# The results are in target/pgo/release (biogenesis-bench, biogenesis).
set -e
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
cd "$root"
host="$(rustc -vV | sed -n 's/^host: //p')"
profdata="$(rustc --print sysroot)/lib/rustlib/$host/bin/llvm-profdata"
[ -x "$profdata" ] || [ -x "$profdata.exe" ] || { echo "llvm-profdata not found: rustup component add llvm-tools"; exit 1; }
dir="$root/target/pgo"
raw="$dir/raw"
rm -rf "$raw" "$dir/merged.profdata"
mkdir -p "$raw"
case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) raww="$(cygpath -m "$raw")"; dirw="$(cygpath -m "$dir")" ;; *) raww="$raw"; dirw="$dir" ;; esac

echo "== instrumented build"
RUSTFLAGS="-Cprofile-generate=$raww" cargo build --release -p biogenesis-cli --target-dir "$dir/gen"
bench="$dir/gen/release/biogenesis-bench"

echo "== training runs"
# (LLVM may warn about value-profile counters running out: harmless.)
"$bench" --frames 3000 --seed 1 --threads 1 --quiet
"$bench" --frames 3000 --seed 2 --threads 0 --quiet
"$bench" --frames 600 --seed 3 --threads 0 --width 20000 --height 20000 --organisms 100000 --scale-atmosphere --quiet

echo "== merge profiles"
"$profdata" merge -o "$dir/merged.profdata" "$raw"

echo "== optimized build"
RUSTFLAGS="-Cprofile-use=$dirw/merged.profdata" cargo build --release --target-dir "$dir" \
  -p biogenesis-cli -p biogenesis-app
echo "built $dir/release/biogenesis-bench and $dir/release/biogenesis"
