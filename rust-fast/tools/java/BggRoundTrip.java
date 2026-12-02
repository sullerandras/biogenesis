package biogenesis;

import java.io.File;
import java.io.PrintStream;

/** Reads a .bgg file with the Java program's validating parser and writes it again. */
public class BggRoundTrip {
  public static void main(String[] a) throws Exception {
    GeneticCode g = new BioXMLParser().parseGeneticCode(new File(a[0]));
    try (PrintStream ps = new PrintStream(new File(a[1]), "UTF-8")) {
      BioXMLParser.writeGeneticCode(ps, g);
    }
    System.out.println("java read " + a[0] + ": " + g.getNGenes() + " genes, symmetry " + g.getSymmetry());
  }
}
