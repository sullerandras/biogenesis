#!/bin/sh
# Checks that exact mode (1 thread) gives bit-for-bit the same world as the Java program.
# Usage: tools/compare.sh [frames] [seed] [width height organisms]
#
# Java is run with -XX:-UseLibmIntrinsic: by default HotSpot replaces Math.sin/cos/pow/log10
# with CPU-specific routines whose last bit can differ from the fdlibm results that Java's
# specification (StrictMath) and this port use; the flag makes the JVM use fdlibm too.
# (Build the Java reference first: tools/java/build.sh)
set -e
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
frames="${1:-1000}"
seed="${2:-0}"
bench="$root/target/release/biogenesis-bench"
[ -x "$bench" ] || [ -x "$bench.exe" ] || (cd "$root" && cargo build --release -p biogenesis-cli)
if [ $# -ge 5 ]; then
  j="$(JAVA_OPTS="-XX:+UnlockDiagnosticVMOptions -XX:-UseLibmIntrinsic $JAVA_OPTS" sh "$here/java/run.sh" "$frames" "$seed" "$3" "$4" "$5" | tail -1)"
  r="$("$bench" --frames "$frames" --seed "$seed" --width "$3" --height "$4" --organisms "$5" --no-scale --quiet | tail -1)"
else
  j="$(JAVA_OPTS="-XX:+UnlockDiagnosticVMOptions -XX:-UseLibmIntrinsic $JAVA_OPTS" sh "$here/java/run.sh" "$frames" "$seed" | tail -1)"
  r="$("$bench" --frames "$frames" --seed "$seed" --quiet | tail -1)"
fi
echo "java: $j"
echo "rust: $r"
jc="${j##*checksum }"
rc="${r##*checksum }"
if [ "$jc" = "$rc" ] && [ -n "$jc" ]; then
  echo "IDENTICAL (frames $frames, seed $seed)"
else
  echo "DIFFERENT (frames $frames, seed $seed)"
  exit 1
fi
