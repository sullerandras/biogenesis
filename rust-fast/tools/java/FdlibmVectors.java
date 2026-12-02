import java.util.Random;

/** Prints test vectors for the fdlibm port: "name x y result" as hex bit patterns. */
public class FdlibmVectors {
  static void p(String n, double x, double y, double r) {
    System.out.println(n + " " + Long.toHexString(Double.doubleToRawLongBits(x)) + " "
        + Long.toHexString(Double.doubleToRawLongBits(y)) + " " + Long.toHexString(Double.doubleToRawLongBits(r)));
  }

  public static void main(String[] a) {
    int n = a.length > 0 ? Integer.parseInt(a[0]) : 200000;
    Random r = new Random(12345);
    double[] special = { 0.0, -0.0, 1.0, -1.0, 2.0, 3.0, 0.5, Math.PI, Math.PI / 2, Math.PI / 4, 1e-300, 1e300,
        Double.MIN_VALUE, Double.MAX_VALUE, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, Double.NaN, 84.0,
        65.0, 1e-10, 1e10, 0.7853981633974483, 2.356194490192345, 100.0, 823549.0 };
    for (double x : special) {
      p("sin", x, 0, StrictMath.sin(x));
      p("cos", x, 0, StrictMath.cos(x));
      p("log10", x, 0, StrictMath.log10(x));
      for (double y : special) {
        p("atan2", x, y, StrictMath.atan2(x, y));
        p("pow", x, y, StrictMath.pow(x, y));
      }
    }
    for (int i = 0; i < n; i++) {
      double scale = Math.pow(10, r.nextInt(12) - 6);
      double x = (r.nextDouble() * 2 - 1) * scale;
      double y = (r.nextDouble() * 2 - 1) * Math.pow(10, r.nextInt(8) - 4);
      p("sin", x, 0, StrictMath.sin(x));
      p("cos", x, 0, StrictMath.cos(x));
      p("atan2", x, y, StrictMath.atan2(x, y));
      p("log10", Math.abs(x), 0, StrictMath.log10(Math.abs(x)));
      p("pow", Math.abs(x), y, StrictMath.pow(Math.abs(x), y));
      p("pow", Math.abs(x), 3.0, StrictMath.pow(Math.abs(x), 3.0));
      double e = r.nextInt(9) - 4;
      p("pow", x, e, StrictMath.pow(x, e));
    }
  }
}
