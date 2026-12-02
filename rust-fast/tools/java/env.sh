# Sourced by build.sh and run.sh: sets java_root, out, CP (class path for javac/java).
root="$(cd "$here/../.." && pwd)"
java_root="${BIOGENESIS_JAVA:-$root/../src/BiogenesisColor}"
out="$root/target/java"
case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*)
    # javac and java are Windows programs here: give them Windows paths.
    lib="$(cygpath -m "$java_root/lib")"
    mkdir -p "$out/classes"
    cls="$(cygpath -m "$out/classes")"
    CP="$cls;$lib/gson-2.10.1.jar;$lib/xchart-3.8.5.jar"
    ;;
  *)
    CP="$out/classes:$java_root/lib/gson-2.10.1.jar:$java_root/lib/xchart-3.8.5.jar"
    ;;
esac
