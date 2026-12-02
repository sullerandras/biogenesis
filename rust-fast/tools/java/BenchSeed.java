package biogenesis;

import java.awt.Dimension;
import java.awt.Frame;
import java.awt.Rectangle;
import java.util.ArrayList;
import java.util.List;

/**
 * Headless reference run of the Java program, used to check the Rust port: creates a world
 * from a seed with the default parameters (preferences are not read), runs it for a number
 * of frames and prints the time per frame and the same checksum as biogenesis-bench.
 *
 * Usage: BenchSeed <frames> <seed> [width height organisms] [threads]
 */
public class BenchSeed {
  static class NullInfoToolbar extends InfoToolbar {
    private static final long serialVersionUID = 1L;
    NullInfoToolbar() { super(null, null); }
    @Override public void changeNChildren() {}
    @Override public void changeNInfected() {}
    @Override public void changeNKills() {}
    @Override public void recalculate() {}
  }

  static final InfoToolbar INFO;
  static {
    try {
      INFO = (InfoToolbar) sun.reflect.ReflectionFactory.getReflectionFactory()
          .newConstructorForSerialization(NullInfoToolbar.class, Object.class.getDeclaredConstructor())
          .newInstance();
    } catch (Exception e) {
      throw new RuntimeException(e);
    }
  }

  static final MainWindowInterface MAIN_WINDOW = new MainWindowInterface() {
    @Override public Frame getFrame() { return null; }
    @Override public World getWorld() { return null; }
    @Override public VisibleWorld getVisibleWorld() { return null; }
    @Override public InfoToolbar getInfoPanel() { return INFO; }
    @Override public BioFile getBioFile() { return null; }
  };

  static final VisibleWorldInterface VISIBLE_WORLD = new VisibleWorldInterface() {
    @Override public MainWindowInterface getMainWindow() { return MAIN_WINDOW; }
    @Override public void repaint() {}
    @Override public void repaint(Rectangle r) {}
    @Override public void setPreferredSize(Dimension d) {}
    @Override public Organism getSelectedOrganism() { return null; }
    @Override public void setSelectedOrganism(Organism o) {}
    @Override public void showDeadToolbar() {}
  };

  public static void main(String[] args) throws Exception {
    final int frames = Integer.parseInt(args[0]);
    final long seed = Long.parseLong(args[1]);
    if (args.length > 4) {
      Utils.WORLD_WIDTH = Integer.parseInt(args[2]);
      Utils.WORLD_HEIGHT = Integer.parseInt(args[3]);
      Utils.INITIAL_ORGANISMS = Integer.parseInt(args[4]);
    }
    Utils.THREAD_COUNT = args.length > 5 ? Integer.parseInt(args[5]) : 1;
    World world = new World(VISIBLE_WORLD);
    Utils.random.setSeed(seed);
    long t0 = System.nanoTime();
    world.genesis();
    System.out.println("genesis " + world.getWidth() + "x" + world.getHeight() + ", population "
        + world.getPopulation() + ", threads " + Utils.THREAD_COUNT + ", seed " + seed + " ("
        + (System.nanoTime() - t0) / 1_000_000 + " ms)");
    final boolean trace = System.getProperty("trace") != null;
    if (trace) System.out.printf("frame 0 checksum %s%n", Long.toHexString(checksum(world)));
    final long start = System.nanoTime();
    long lap = start;
    for (int i = 1; i <= frames; i++) {
      world.time();
      if (trace) System.out.printf("frame %d checksum %s%n", i, Long.toHexString(checksum(world)));
      if (i % 100 == 0 || i == frames) {
        long now = System.nanoTime();
        int lapFrames = i % 100 == 0 ? 100 : i % 100;
        System.out.printf("frame %d, population %d, %.2f ms/frame%n", i, world.getPopulation(),
            (now - lap) / 1e6 / lapFrames);
        lap = now;
      }
    }
    double totalMs = (System.nanoTime() - start) / 1e6;
    System.out.printf("total %.0f ms, %.3f ms/frame, population %d, checksum %s%n", totalMs,
        totalMs / frames, world.getPopulation(), Long.toHexString(checksum(world)));
    System.exit(0);
  }

  static long checksum(World world) {
    List<Organism> organisms;
    synchronized (world._organisms) {
      organisms = new ArrayList<>(world._organisms);
    }
    organisms.sort((a, b) -> Integer.compare(a._ID, b._ID));
    long h = 17;
    for (Organism o : organisms) {
      h = h * 31 + o._ID;
      h = h * 31 + Double.doubleToLongBits(o._dCenterX);
      h = h * 31 + Double.doubleToLongBits(o._dCenterY);
      h = h * 31 + Double.doubleToLongBits(o._theta);
      h = h * 31 + Double.doubleToLongBits(o._energy);
      h = h * 31 + o._growthRatio;
    }
    h = h * 31 + Double.doubleToLongBits(world.getO2());
    h = h * 31 + Double.doubleToLongBits(world.getCO2());
    return h;
  }
}
