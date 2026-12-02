#!/bin/sh
# Runs the Java reference: tools/java/run.sh <frames> <seed> [width height organisms] [threads]
# JAVA_OPTS adds JVM options (e.g. -Dtrace=1 prints a checksum every frame).
here="$(cd "$(dirname "$0")" && pwd)"
. "$here/env.sh"
exec java -Djava.awt.headless=true $JAVA_OPTS -cp "$CP" biogenesis.BenchSeed "$@"
