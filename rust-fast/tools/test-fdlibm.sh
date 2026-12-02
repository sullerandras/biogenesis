#!/bin/sh
# Checks the fdlibm port (rt/fdlibm.rs) against Java's StrictMath on about 1.4 million inputs.
set -e
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
mkdir -p "$root/target/java"
out="$root/target/java/fdlibm-vectors.txt"
java "$here/java/FdlibmVectors.java" "${1:-200000}" > "$out"
case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) out="$(cygpath -m "$out")" ;; esac
cd "$root" && FDLIBM_VECTORS="$out" cargo test --release -p biogenesis-core --test fdlibm -- --nocapture
