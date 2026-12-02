#!/bin/sh
# Compiles the original Java program plus BenchSeed (the reference run) into
# target/java/classes. Usage: tools/java/build.sh [perf-patches]
#   perf-patches: "none" (default, upstream code) or e.g. "sym,contact" (perf/perf_patch.py).
set -e
here="$(cd "$(dirname "$0")" && pwd)"
. "$here/env.sh"
patches="${1:-none}"
rm -rf "$out/src" "$out/classes"
mkdir -p "$out/src" "$out/classes"
# Some upstream sources are Windows-1252, the others UTF-8: convert all to UTF-8.
(cd "$java_root/src" && find . -name '*.java') | while read -r f; do
  mkdir -p "$out/src/$(dirname "$f")"
  if iconv -f UTF-8 -t UTF-8 "$java_root/src/$f" > /dev/null 2>&1; then
    cp "$java_root/src/$f" "$out/src/$f"
  else
    iconv -f WINDOWS-1252 -t UTF-8 "$java_root/src/$f" > "$out/src/$f"
  fi
done
if [ "$patches" != "none" ]; then
  PERF_PATCHES="$patches" python "$java_root/perf/perf_patch.py" "$out/src"
fi
cp "$here/BenchSeed.java" "$out/src/biogenesis/BenchSeed.java"
(cd "$out" && javac -nowarn -Xlint:none -encoding UTF-8 -cp "$CP" -sourcepath src -d classes \
  src/biogenesis/BenchSeed.java 2>&1 | grep -v '^Note:' || true)
cp -r "$java_root/src/biogenesis/messages" "$out/classes/biogenesis/" 2>/dev/null || true
echo "built $out/classes (patches: $patches)"
