#!/bin/sh
# Regenerates biogenesis-core/src/gen/*.rs from the Java sources.
# Usage: tools/j2r/run.sh [--unpacked]
set -e
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
java_root="${BIOGENESIS_JAVA:-$root/../src/BiogenesisColor}"
X="--add-exports jdk.compiler/com.sun.tools.javac"
java $X.api=ALL-UNNAMED $X.code=ALL-UNNAMED $X.tree=ALL-UNNAMED $X.util=ALL-UNNAMED \
  "$here/J2R.java" "$java_root/src" "$java_root/lib" "$root/biogenesis-core/src/gen" "$@"
