# Biogenesis (Color Mod) in Rust

A port of the Java program in `../src/BiogenesisColor` (Biogenesis by Joan Queralt Molina,
Color Mod by MarcoDBAA, performance work by Richard David Williams and Andras Suller).
License: GPL-2.0-or-later, like the original.

- With **one thread** it moves organisms in Java's order and gives **bit for bit the same
  world** as the Java program.
- With **more threads** it moves distant organisms at the same time: much faster, with
  **the same result for any thread count** (not Java's result: every task has its own
  random stream).

## Layout

| Path | What |
|---|---|
| `tools/j2r/J2R.java` | Translator: uses the JDK's own compiler to turn `Organism`, `GeneticCode`, `Gene` and `Utils` into Rust (`tools/j2r/run.sh` regenerates `biogenesis-core/src/gen/`) |
| `biogenesis-core/src/gen/` | The translated code (about 28,000 lines of `organism.rs`), plus `extra.rs` written by hand |
| `biogenesis-core/src/rt/` | Runtime that makes the translated code behave like Java: handles and GC, `java.util.Random`, fdlibm, AWT geometry, strings, and the two SIMD kernels (`bounds.rs`, `touch.rs`) |
| `biogenesis-core/src/world.rs`, `grid.rs`, `java_hash_set.rs` | The world, the collision grid, Java's `HashSet` order |
| `biogenesis-core/src/parallel.rs` | The deterministic parallel executor |
| `biogenesis-core/src/persist.rs`, `organism_file.rs` | World files and organism files |
| `biogenesis-cli` | `biogenesis-bench`: headless runs with a checksum |
| `biogenesis-app` | `biogenesis`: the viewer |
| `tools/java/` | Builds and runs the original Java program as the reference |

## Build and run

    cargo build --release
    target/release/biogenesis                  # viewer
    target/release/biogenesis-bench --frames 1000 --seed 1 --threads 8 --profile

`--threads 1` is exact Java order; `--threads 0` is one thread per physical core.
`cargo build --release --features biogenesis-core/prof -p biogenesis-cli` adds collision-path
counters to `--profile`. `sh tools/pgo.sh` makes a profile-guided build in `target/pgo/release`
(needs `rustup component add llvm-tools`).

## The viewer

`biogenesis` has the Java program's window:

- **Game**: New world (size, seed, organisms), Start/Stop, One frame, Open/Save world, Quit.
- **Global actions**: increase or decrease CO2, CO, CH4, detritus, N2 and NH3, Kill all,
  Disperse all dead.
- **World**: Statistics (numbers and a graph of the population, the clades or any gas over
  time), Parameters (every parameter of the Java dialog, in tabs, with OK and Default), Logs.
- **Speed**: frames per second, and the thread count (1 = exactly like Java).
- **Click** an organism to select it: a toolbar shows its generation, age, energy, mass,
  children, kills, infections, symmetry, genes, rates and clade, with Feed, Weaken, Kill,
  Force reproduction, Rejuvenate, Copy, Export and Track (Revive and Disperse for a corpse).
- **Right click**: the same actions, plus Paste here, Create random organism here and
  Import organism here.
- Keys: Space start/stop, `.` one frame, R render, P 1 thread/parallel, N new world, F track,
  Home fit, +/- speed, Esc deselect, Delete kill, Ctrl+O/S open/save, Ctrl+C/V copy/paste.

Lines have a thickness in world units, like Java's lines under its zoom: zoomed in, an
organism's lines get thicker with it; zoomed out they stay about a pixel wide, and organisms
smaller than two pixels are dots.

Not in this port: the genetic laboratory, network connections (biological corridors),
automatic backups, saving an organism's image, the clade analyzer, and translations.

## World sizes

Java's starting numbers are for a world of 7200 x 7200. A new world of another size starts
with the same numbers per area: k times the organisms and k times the atmosphere for k
times the area, and every formula that looks at an amount of gas (how much a plant can take,
the reactions' thresholds, the Increase/Decrease actions) looks at the amount per Java-sized
world. So an organism lives in the same chemistry whatever the size. At Java's size this is
Java's arithmetic bit for bit. `--no-scale` (or the checkbox in New world) gives Java's
absolute numbers at any size instead.

## Files

- **Worlds** (`.bgrw`, `persist.rs`): one gzip stream with every field of every organism,
  the atmosphere, counters, the random generator and the organism set's table size, so a
  loaded world continues exactly like the one that was never saved (exact and parallel
  mode). Shared genetic codes are stored once. A file from a build with other organism
  fields, or a damaged file, is refused and the current world stays. Parameters
  (Java's preferences) are not in the file, as in Java.
- **Organisms** (`.bgg`, `organism_file.rs`): the Java program's XML, with the same DTD and
  value checks; files go both ways between the two programs.

Command line: `biogenesis-bench --load FILE --save FILE --import
FILE.bgg --export FILE.bgg` (import goes to the middle of the world, export takes the
living organism with the lowest ID).

## Checks

    sh tools/java/build.sh          # compile the Java reference once (needs a JDK)
    sh tools/compare.sh 3000 1      # exact mode against Java: frames, seed
    sh tools/test-fdlibm.sh         # the fdlibm port against Java's StrictMath
    cargo test --release            # Random, same world for any thread count, file round trips

`compare.sh` runs Java with `-XX:-UseLibmIntrinsic`. By default HotSpot replaces
`Math.sin/cos/pow/log10` with CPU-specific routines whose last bit can differ from the
fdlibm results that Java specifies for `StrictMath`; with them the Java program itself
gives a different world from about frame 4 on. The port always uses fdlibm.

## Measured (this PC: 8 cores / 16 threads; default world 7200², 12,500 organisms, seed 1)

| Run | 1000 frames | 3000 frames |
|---|---|---|
| Java 26 (upstream source, 1 thread) | 13.0 ms/frame | 15.7 ms/frame |
| Rust, 1 thread (exact) | 4.7 ms/frame (2.8x) | 5.7 ms/frame (2.7x) |
| Rust, 4 threads | 1.7 ms/frame | |
| Rust, 8 threads | 1.2 ms/frame (11x) | 1.4 ms/frame (11x) |
| Rust, 16 threads | 1.0 ms/frame (12.5x) | |

Large world (20000², 100,000 organisms, 500 frames): 36.8 ms/frame on 1 thread,
11.9 ms/frame on 8 (this size is limited by memory access, not by the scheduler).
The Java numbers are without the Java repository's own `perf/` patches.

## Compared with the earlier Rust port (`Biogenesis.exe`, Bevy)

Same settings file and seed, drawing off, PGO builds of both. The other program has no
headless mode: its figures are single readings of its status bar from `--screenshot` runs.

| World, threads, age | Other port | This port |
|---|---|---|
| 20000², 100,000 organisms, 1 thread, frame ~200 | 61.2 ms | ~52 ms |
| same, 8 threads, frame ~600 | 19.0 ms | 18.2 ms |
| same, 16 threads, frame ~700 | 15.1 ms | 12.8 ms |
| 7200², 12,500 organisms, 1 thread, frame ~1,900 | 6.66 ms | 6.3 ms |
| same, 1 thread, frame ~5,200 (clustered) | 12.3 ms | 13.6 ms |
| same, 8 threads, frames 5,000 to 19,000 (clustered) | 2.4 to 2.8 ms | 2.3 to 4.0 ms, 2.8 on average over the whole run |
| creating the 100,000-organism world | a few seconds at most | 0.27 s |

In parallel mode the two programs evolve different worlds from the same seed (different
random streams), so late in a run they are not timing the same crowd. This port is level or
ahead except while its world is most tightly clustered: inside a cluster nearly every task
conflicts with its neighbours, and the longest chain of dependent tasks (about 1.5 ms)
limits the frame. `tools/re/capture-status.ps1` reads the other program's status bar.

## What makes it fast

- **Packed per-segment arrays**: Java's ~50 per-segment arrays of an organism are three
  vectors of small structs (`OrganismSeg` 24 bytes, `OrganismShape` 32, `OrganismReactions` 160).
- **Handles and a between-frames GC** (`rt/gc.rs`): copying a reference costs nothing; a
  mark-and-sweep with epoch stamps frees unreachable organisms, genetic codes and genes.
- **AVX `calculateBounds`** (`rt/bounds.rs`), chosen when the program runs; **SIMD contact
  fast exit** (`rt/touch.rs`) that answers "these two don't touch" 8 segment boxes at a time
  and otherwise runs the translated Java code. Both keep Java's results exactly.
- **Collision query**: candidates are tested against a dense mirror of all rectangles, then
  against the moving organism's own segments, and only then is the other organism's data
  read. The fields that read needs sit in the first cache line of an organism.
- **CSR collision grid** rebuilt every frame (parallel for big worlds) with Java's cell
  size and candidate order.
- **Parallel executor**: influence boxes (an organism's reach plus the reach of everything
  it can touch), blocks of grid cells that are cut into four wherever they hold more than
  96 organisms, a conflict graph with greedy colouring, a dependency DAG run on rayon, private task contexts
  (atmosphere quota, random stream, births and deaths) merged in a fixed order. A task may
  only query the grid inside its box; anything else is answered "blocked" and counted
  (`--profile` prints the count; it is 0 in every run so far).
- **Viewer**: the simulation has its own thread; the whole world is one line list, one
  pipeline, one draw call; the GPU glides organisms between simulation frames; organisms
  smaller than two pixels are drawn as dots; geometry is built in parallel.

## Differences from the Java program

- Biological corridors (network links), the lab and the statistics window are not ported.
- World files are this port's own format (`.bgrw`); the Java program's `.bgw` worlds
  (Java object serialization) can't be read. Organism files (`.bgg`) are the Java format.
- Children born in a parallel frame get their final ID when the frame is merged, so IDs
  stay consecutive whatever the number of tasks.
- `sin`/`cos` of angles above about 823,000 radians fall back to the platform's functions
  (the simulation would need millions of frames of constant spinning to get there).
