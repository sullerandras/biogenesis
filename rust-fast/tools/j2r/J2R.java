// J2R: translates the simulation classes of Biogenesis (Java) into Rust.
//
// It uses javac itself to parse and type-check the Java sources, then walks the
// attributed trees, so every expression's type and every name's symbol is known.
// The output keeps Java's semantics exactly (integer wrap-around, casts,
// evaluation order of the statements, switch fall-through, ...). Objects are
// reached through `JRef<T>` handles and all generated functions are `unsafe fn`.
//
// Run: see tools/j2r/run.sh
import com.sun.source.tree.CompilationUnitTree;
import com.sun.source.util.JavacTask;
import com.sun.tools.javac.api.JavacTool;
import com.sun.tools.javac.code.Flags;
import com.sun.tools.javac.code.Symbol;
import com.sun.tools.javac.code.Symbol.*;
import com.sun.tools.javac.code.Type;
import com.sun.tools.javac.code.TypeTag;
import com.sun.tools.javac.tree.JCTree;
import com.sun.tools.javac.tree.JCTree.*;
import com.sun.tools.javac.tree.TreeInfo;

import javax.tools.*;
import java.io.*;
import java.nio.charset.Charset;
import java.nio.file.*;
import java.util.*;

public class J2R {
  // ---- configuration -------------------------------------------------------------------------

  /** Classes whose objects live on the GC heap and are reached through JRef. */
  static final Set<String> REF = Set.of("biogenesis.Organism", "biogenesis.GeneticCode", "biogenesis.Gene",
      "biogenesis.World");
  /** Classes translated to plain Rust values (Copy structs), written by hand in rt/. */
  static final Map<String, String> VAL = new HashMap<>();
  static {
    VAL.put("java.awt.Rectangle", "Rectangle");
    VAL.put("java.awt.Color", "Color");
    VAL.put("java.awt.Point", "Point");
    VAL.put("java.awt.Dimension", "Dimension");
    VAL.put("java.awt.geom.Point2D", "Point2D");
    VAL.put("java.awt.geom.Point2D.Double", "Point2D");
    VAL.put("java.awt.geom.Line2D", "Line2D");
    VAL.put("java.awt.geom.Line2D.Double", "Line2D");
    VAL.put("java.awt.geom.Rectangle2D", "Rectangle");
    VAL.put("java.awt.geom.RectangularShape", "Rectangle");
    VAL.put("biogenesis.ExLine2DDouble", "Line2D");
    VAL.put("biogenesis.Vector2D", "Vector2D");
  }
  /** Methods that are not translated (drawing, GUI, serialization, written by hand). */
  static final Map<String, Set<String>> SKIP = new HashMap<>();
  static {
    SKIP.put("Organism", Set.of("draw", "getImage", "hashCode", "equals", "getGeneColor"));
    SKIP.put("GeneticCode", Set.of("draw", "clone"));
    SKIP.put("Gene", Set.of("clone"));
  }
  /** Methods with a hand-written kernel in rt/: the translation is emitted as `name__java`. */
  static final Set<String> KERNELS = Set.of("Organism.calculateBounds");
  /** Utils: only these methods are translated. */
  static final Set<String> UTILS_METHODS = Set.of("randomSign", "min", "max", "between", "randomMutation",
      "coordinateMutation");

  /** Per-segment arrays of Organism packed into one Vec of structs each (PACKED_GROUPS). */
  static final Map<String, String> PACKED = new HashMap<>();
  static final LinkedHashMap<String, List<String>> GROUPS = new LinkedHashMap<>();
  static boolean packed = true;

  static final Set<String> KEYWORDS = Set.of("as", "break", "const", "continue", "crate", "else", "enum", "extern",
      "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
      "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "async",
      "await", "dyn", "abstract", "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized",
      "virtual", "yield", "try", "gen", "this");

  // ---- state ---------------------------------------------------------------------------------

  StringBuilder out = new StringBuilder();
  int indent = 0;
  int labelCounter = 0;
  ClassSymbol curClass;
  MethodSymbol curMethod;
  boolean inStaticContext;
  /** Stack of break targets (loops and switches) and continue targets (loops). */
  Deque<String[]> breakables = new ArrayDeque<>(); // {kind, breakLabel, continueStmt}
  static List<String> warnings = new ArrayList<>();
  static Map<String, JCClassDecl> classes = new HashMap<>();
  /** class simple name -> method name -> number of translated overloads */
  static Map<String, Map<String, Integer>> overloads = new HashMap<>();

  // ---- main ----------------------------------------------------------------------------------

  public static void main(String[] args) throws Exception {
    Path src = Paths.get(args[0]); // .../src
    Path lib = Paths.get(args[1]); // .../lib
    Path outDir = Paths.get(args[2]); // gen/
    if (args.length > 3 && args[3].equals("--unpacked")) packed = false;

    GROUPS.put("OrganismSeg", List.of("_m", "x1", "y1", "x2", "y2"));
    GROUPS.put("OrganismShape",
        List.of("_startPointX", "_startPointY", "_endPointX", "_endPointY", "_mphoto", "_segColor"));
    GROUPS.put("OrganismReactions", new ArrayList<>());
    if (packed) {
      for (var e : GROUPS.entrySet()) for (String f : e.getValue()) PACKED.put(f, e.getKey());
    }

    JavacTool tool = JavacTool.create();
    StandardJavaFileManager fm = tool.getStandardFileManager(null, null, Charset.forName("ISO-8859-1"));
    List<File> files = new ArrayList<>();
    for (String n : new String[] { "Organism", "GeneticCode", "Gene", "Utils", "World" })
      files.add(src.resolve("biogenesis/" + n + ".java").toFile());
    StringBuilder cp = new StringBuilder();
    try (var ds = Files.newDirectoryStream(lib, "*.jar")) {
      for (Path p : ds) cp.append(p).append(File.pathSeparator);
    }
    List<String> opts = List.of("-proc:none", "-nowarn", "-encoding", "ISO-8859-1", "-sourcepath", src.toString(),
        "-classpath", cp.toString(), "-XDsuppressNotes", "-Xlint:none", "-d",
        Files.createTempDirectory("j2r").toString());
    DiagnosticCollector<JavaFileObject> diags = new DiagnosticCollector<>();
    JavacTask task = tool.getTask(null, fm, diags, opts, null, fm.getJavaFileObjectsFromFiles(files));
    List<CompilationUnitTree> units = new ArrayList<>();
    for (CompilationUnitTree u : task.parse()) units.add(u);
    task.analyze();
    for (var d : diags.getDiagnostics())
      if (d.getKind() == Diagnostic.Kind.ERROR) System.err.println("javac: " + d);

    for (CompilationUnitTree u : units)
      for (JCTree t : ((JCCompilationUnit) u).defs)
        if (t instanceof JCClassDecl cd) classes.put(cd.sym.getSimpleName().toString(), cd);

    // The reaction arrays of Organism form the third packed group.
    for (JCTree m : classes.get("Organism").defs)
      if (m instanceof JCVariableDecl v && v.name.toString().matches("_seg[a-z]+Reaction")) {
        GROUPS.get("OrganismReactions").add(v.name.toString());
        if (packed) PACKED.put(v.name.toString(), "OrganismReactions");
      }

    Files.createDirectories(outDir);
    for (String n : new String[] { "Organism", "GeneticCode", "Gene" }) {
      J2R j = new J2R();
      j.emitRefClass(classes.get(n));
      Files.writeString(outDir.resolve(snake(n) + ".rs"), j.out.toString());
    }
    J2R j = new J2R();
    j.emitUtils(classes.get("Utils"));
    Files.writeString(outDir.resolve("utils.rs"), j.out.toString());

    Collections.sort(warnings);
    Files.writeString(outDir.resolve("j2r-warnings.txt"), String.join("\n", warnings) + "\n");
    System.err.println(warnings.size() + " warnings (see j2r-warnings.txt)");
  }

  static String snake(String n) {
    return n.replaceAll("([a-z])([A-Z])", "$1_$2").toLowerCase();
  }

  // ---- output helpers ------------------------------------------------------------------------

  void line(String s) {
    out.append("    ".repeat(indent)).append(s).append('\n');
  }

  void warn(JCTree t, String msg) {
    warnings.add((curClass == null ? "?" : curClass.getSimpleName()) + "."
        + (curMethod == null ? "?" : curMethod.getSimpleName()) + ": " + msg + " :: "
        + (t == null ? "" : t.toString().replace('\n', ' ').substring(0, Math.min(120, t.toString().length()))));
  }

  static String id(String n) {
    return KEYWORDS.contains(n) ? n + "_" : n;
  }

  // ---- types ---------------------------------------------------------------------------------

  static String qname(Type t) {
    return t.tsym.getQualifiedName().toString();
  }

  static boolean isRef(Type t) {
    return t.hasTag(TypeTag.CLASS) && REF.contains(qname(t));
  }

  static boolean isVal(Type t) {
    return t.hasTag(TypeTag.CLASS) && VAL.containsKey(qname(t));
  }

  static boolean isString(Type t) {
    return t.hasTag(TypeTag.CLASS) && qname(t).equals("java.lang.String");
  }

  static boolean isPrim(Type t) {
    return t.isPrimitive();
  }

  static boolean isNull(Type t) {
    return t.hasTag(TypeTag.BOT);
  }

  static String rtype(Type t) {
    switch (t.getTag()) {
      case INT: return "i32";
      case LONG: return "i64";
      case DOUBLE: return "f64";
      case FLOAT: return "f32";
      case BOOLEAN: return "bool";
      case CHAR: return "u16";
      case BYTE: return "i8";
      case SHORT: return "i16";
      case VOID: return "()";
      case ARRAY: return "Vec<" + rtype(((Type.ArrayType) t).elemtype) + ">";
      case CLASS: {
        String q = qname(t);
        if (REF.contains(q)) return "JRef<" + t.tsym.getSimpleName() + ">";
        if (VAL.containsKey(q)) return VAL.get(q);
        if (q.equals("java.lang.String")) return "JStr";
        if (q.equals("java.lang.Object")) return "JObject";
        return t.tsym.getSimpleName().toString();
      }
      default: return "/*?" + t + "*/()";
    }
  }

  /** One-letter code of a parameter type, used to tell overloads apart. */
  static String code(Type t) {
    switch (t.getTag()) {
      case INT: return "i";
      case LONG: return "j";
      case DOUBLE: return "d";
      case FLOAT: return "f";
      case BOOLEAN: return "z";
      case CHAR: return "c";
      case BYTE: return "b";
      case SHORT: return "s";
      case ARRAY: return "A" + code(((Type.ArrayType) t).elemtype);
      case CLASS: {
        String q = qname(t);
        if (VAL.containsKey(q)) return VAL.get(q).substring(0, 1);
        if (q.equals("java.lang.String")) return "S";
        if (q.equals("biogenesis.Organism")) return "O";
        if (q.equals("biogenesis.GeneticCode")) return "G";
        if (q.equals("biogenesis.World")) return "W";
        return "X";
      }
      default: return "X";
    }
  }

  static String codes(MethodSymbol m) {
    StringBuilder sb = new StringBuilder();
    for (VarSymbol p : m.params()) sb.append(code(p.type));
    return sb.toString();
  }

  static String zero(Type t) {
    switch (t.getTag()) {
      case INT: return "0i32";
      case LONG: return "0i64";
      case DOUBLE: return "0.0f64";
      case FLOAT: return "0.0f32";
      case BOOLEAN: return "false";
      case CHAR: return "0u16";
      case BYTE: return "0i8";
      case SHORT: return "0i16";
      case ARRAY: return "Vec::new()";
      case CLASS: {
        String q = qname(t);
        if (REF.contains(q)) return "JRef::null()";
        if (VAL.containsKey(q)) return VAL.get(q) + "::NULL";
        if (q.equals("java.lang.String")) return "JStr::NULL";
        return rtype(t) + "::NULL";
      }
      default: return "Default::default()";
    }
  }

  // ---- naming of methods -----------------------------------------------------------------------

  static boolean translated(MethodSymbol m) {
    String c = m.owner.getSimpleName().toString();
    String n = m.getSimpleName().toString();
    if (c.equals("Utils")) return UTILS_METHODS.contains(n);
    if (SKIP.containsKey(c) && SKIP.get(c).contains(n)) return false;
    return true;
  }

  /** Rust name of a method of one of our own classes (translated or hand-written World). */
  static String ownMethodName(MethodSymbol m) {
    String c = m.owner.getSimpleName().toString();
    String n = m.isConstructor() ? "new" : m.getSimpleName().toString();
    int count = 0;
    for (Symbol s : m.owner.members().getSymbols())
      if (s instanceof MethodSymbol ms && (m.isConstructor() ? ms.isConstructor() : ms.getSimpleName().toString().equals(n)))
        count++;
    if (count > 1 || m.isConstructor()) return n + "_" + codes(m);
    return id(n);
  }

  // ---- classes -------------------------------------------------------------------------------

  void header() {
    line("// Generated by tools/j2r from the Java sources. Do not edit.");
    line("#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_parens, unused_mut,");
    line("    unused_variables, unused_assignments, unused_labels, unreachable_code, dead_code, unused_unsafe,");
    line("    clippy::all, static_mut_refs, unused_braces, unreachable_patterns, unused_imports, dangerous_implicit_autorefs)]");
    line("use crate::rt::*;");
    line("use crate::gen::*;");
    line("use crate::world::World;");
    line("use crate::persist::{Persist, Reader, Writer};");
    line("");
  }

  void emitRefClass(JCClassDecl cd) {
    curClass = cd.sym;
    String name = cd.sym.getSimpleName().toString();
    header();
    boolean isOrg = name.equals("Organism");
    List<JCVariableDecl> fields = new ArrayList<>();
    List<JCVariableDecl> statics = new ArrayList<>();
    for (JCTree m : cd.defs)
      if (m instanceof JCVariableDecl v) {
        if ((v.sym.flags() & Flags.STATIC) != 0) statics.add(v);
        else fields.add(v);
      }
    if (isOrg && packed) {
      for (var g : GROUPS.entrySet()) {
        line("#[derive(Clone, Copy)]");
        line("#[repr(C)]");
        line("pub struct " + g.getKey() + " {");
        for (String f : g.getValue()) {
          Type ft = null;
          for (JCVariableDecl v : fields) if (v.name.toString().equals(f)) ft = ((Type.ArrayType) v.sym.type).elemtype;
          line("    pub " + f + ": " + rtype(ft) + ",");
        }
        line("}");
        line("impl " + g.getKey() + " {");
        line("    pub const ZERO: " + g.getKey() + " = " + g.getKey() + " {");
        for (String f : g.getValue()) {
          Type ft = null;
          for (JCVariableDecl v : fields) if (v.name.toString().equals(f)) ft = ((Type.ArrayType) v.sym.type).elemtype;
          line("        " + f + ": " + zero(ft) + ",");
        }
        line("    };");
        line("}");
        // Saving and loading (world files): field by field.
        line("impl Persist for " + g.getKey() + " {");
        line("    unsafe fn save(&self, w: &mut Writer) {");
        for (String f : g.getValue()) line("        self." + f + ".save(w);");
        line("    }");
        line("    unsafe fn load(r: &mut Reader) -> Result<Self, String> {");
        line("        Ok(" + g.getKey() + " {");
        for (String f : g.getValue()) line("            " + f + ": Persist::load(r)?,");
        line("        })");
        line("    }");
        line("}");
      }
    }
    if (isOrg && packed) {
      // The fields another organism's collision test reads first (rectangle, centre,
      // segment count and vector, energy) fill exactly the first cache line; the rest
      // follows by decreasing alignment so there is no padding.
      line("#[repr(C, align(64))]");
      line("pub struct " + name + " {");
      line("    pub __super: Rectangle,");
      line("    pub _centerX: i32,");
      line("    pub _centerY: i32,");
      line("    pub _segments: i32,");
      line("    pub __idx: u32,");
      line("    pub _energy: f64,");
      line("    pub __seg: Vec<OrganismSeg>,");
      // Second cache line: what planning a frame and starting a move read next.
      line("    pub dx: f64,");
      line("    pub dy: f64,");
      line("    pub _dCenterX: f64,");
      line("    pub _dCenterY: f64,");
      line("    pub _infectedGeneticCode: JRef<GeneticCode>,");
      line("    pub _savedGeneticCode: JRef<GeneticCode>,");
      line("    pub _theta: f64,");
      line("    pub _growthRatio: i32,");
      line("    pub hasGrown: i32,");
      line("    pub __trig: [f64; 3],");
      Set<String> hot = Set.of("_centerX", "_centerY", "_segments", "_energy", "dx", "dy", "_dCenterX",
          "_dCenterY", "_infectedGeneticCode", "_savedGeneticCode", "_theta", "_growthRatio", "hasGrown");
      for (int pass = 0; pass < 3; pass++) {
        if (pass == 0) {
          line("    pub __shape: Vec<OrganismShape>,");
          line("    pub __react: Vec<OrganismReactions>,");
        }
        for (JCVariableDecl v : fields) {
          String fn = v.name.toString();
          if (PACKED.containsKey(fn) || hot.contains(fn)) continue;
          String ty = rtype(v.sym.type);
          int cls = ty.equals("bool") || ty.equals("VisibleWorldInterface") ? 2
              : ty.equals("i32") || ty.equals("Color") || ty.equals("Rectangle") || ty.equals("f32") ? 1 : 0;
          if (cls == pass) line("    pub " + id(fn) + ": " + ty + ",");
        }
        if (pass == 1) line("    pub __gc: GcHeader,");
      }
      line("}");
      line("const _: () = assert!(std::mem::offset_of!(Organism, __seg) + 24 == 64);");
      line("const _: () = assert!(std::mem::offset_of!(Organism, hasGrown) + 4 == 128);");
    } else {
      line("pub struct " + name + " {");
      if (isOrg) line("    pub __super: Rectangle,");
      for (JCVariableDecl v : fields) {
        if (PACKED.containsKey(v.name.toString()) && isOrg) continue;
        line("    pub " + id(v.name.toString()) + ": " + rtype(v.sym.type) + ",");
      }
      if (isOrg) line("    pub __idx: u32,");
      line("    pub __gc: GcHeader,");
      line("}");
    }
    line("");
    line("impl " + name + " {");
    indent++;
    for (JCVariableDecl v : statics) {
      Object cv = v.sym.getConstantValue();
      if (cv != null && v.sym.type.isPrimitive())
        line("pub const " + v.name + ": " + rtype(v.sym.type) + " = " + literal(cv, v.sym.type) + ";");
    }
    // Field initializers.
    inStaticContext = false;
    line("pub unsafe fn __default() -> " + name + " {");
    indent++;
    line(name + " {");
    indent++;
    if (isOrg) line("__super: Rectangle::new_(),");
    for (JCVariableDecl v : fields) {
      if (PACKED.containsKey(v.name.toString()) && isOrg) continue;
      String init = v.init == null ? zero(v.sym.type) : expr(v.init, v.sym.type);
      line(id(v.name.toString()) + ": " + init + ",");
    }
    if (isOrg && packed) {
      line("__seg: Vec::new(),");
      line("__shape: Vec::new(),");
      line("__react: Vec::new(),");
    }
    if (isOrg) line("__idx: u32::MAX,");
    if (isOrg && packed) line("__trig: [f64::NAN; 3],");
    line("__gc: GcHeader::new(),");
    indent--;
    line("}");
    indent--;
    line("}");
    // Saving and loading (world files): every field, in declaration order. The layout
    // string goes into the file so a file written with other fields is rejected.
    {
      List<String> names = new ArrayList<>();
      StringBuilder layout = new StringBuilder(name + "{");
      if (isOrg) {
        names.add("__super");
        layout.append("__super:Rectangle,");
      }
      for (JCVariableDecl v : fields) {
        if (PACKED.containsKey(v.name.toString()) && isOrg) continue;
        names.add(id(v.name.toString()));
        layout.append(v.name).append(':').append(rtype(v.sym.type)).append(',');
      }
      if (isOrg && packed) {
        for (var g : GROUPS.entrySet()) {
          names.add(groupField(g.getKey()));
          layout.append(groupField(g.getKey())).append(":Vec<").append(g.getKey()).append('{');
          for (String f : g.getValue()) {
            Type ft = null;
            for (JCVariableDecl v : fields) if (v.name.toString().equals(f)) ft = ((Type.ArrayType) v.sym.type).elemtype;
            layout.append(f).append(':').append(rtype(ft)).append(',');
          }
          layout.append("}>,");
        }
      }
      layout.append("}");
      line("pub const __LAYOUT: &'static str = \"" + layout + "\";");
      line("pub unsafe fn __save(&self, w: &mut Writer) {");
      for (String n : names) line("    self." + n + ".save(w);");
      line("}");
      line("pub unsafe fn __load(r: &mut Reader) -> Result<" + name + ", String> {");
      line("    Ok(" + name + " {");
      for (String n : names) line("        " + n + ": Persist::load(r)?,");
      if (isOrg) line("        __idx: u32::MAX,");
      if (isOrg && packed) line("        __trig: [f64::NAN; 3],");
      line("        __gc: GcHeader::new(),");
      line("    })");
      line("}");
    }
    for (JCTree m : cd.defs)
      if (m instanceof JCMethodDecl md) {
        if (!translated(md.sym)) continue;
        if (md.sym.isConstructor() && name.equals("GeneticCode") && codes(md.sym).startsWith("X")) continue;
        if (md.sym.getSimpleName().toString().equals("readObject")) continue;
        emitMethod(md, name);
      }
    indent--;
    line("}");
  }

  List<String[]> params = new ArrayList<>();

  void emitUtils(JCClassDecl cd) {
    curClass = cd.sym;
    header();
    line("pub mod Utils {");
    indent++;
    line("use super::*;");
    inStaticContext = true;
    for (JCTree m : cd.defs) {
      if (m instanceof JCVariableDecl v && (v.sym.flags() & Flags.STATIC) != 0) {
        Type t = v.sym.type;
        boolean fin = (v.sym.flags() & Flags.FINAL) != 0;
        String n = id(v.name.toString());
        String init = null;
        String ty = null;
        if (t.isPrimitive()) {
          ty = rtype(t);
          if (v.init == null) init = zero(t);
          else if (v.init.type.constValue() != null) init = literal(v.init.type.constValue(), t);
          else if (v.init instanceof JCLiteral || v.init instanceof JCUnary || v.init instanceof JCBinary
              || v.init instanceof JCIdent || v.init instanceof JCTypeCast || v.init instanceof JCParens)
            init = staticInit(v.init, t);
        } else if (isVal(t) && VAL.get(qname(t)).equals("Color") && v.init instanceof JCNewClass nc) {
          ty = "Color";
          init = expr(nc, t);
        } else if (isString(t) && v.init != null && v.init.type.constValue() != null) {
          ty = "JStr";
          init = "JStr::lit(" + strLit((String) v.init.type.constValue()) + ")";
        } else if (t.hasTag(TypeTag.ARRAY) && v.init instanceof JCNewArray na && na.elems != null) {
          init = arrayConst(na, t);
          ty = arrayConstType(na, t);
        }
        if (init == null || init.contains("/*?")) {
          line("// skipped: " + rtype(t) + " " + n);
          continue;
        }
        line("pub static " + (fin ? "" : "mut ") + n + ": " + ty + " = " + init + ";");
        if (!fin && t.isPrimitive()) params.add(new String[] { n, ty });
      }
    }
    for (JCTree m : cd.defs)
      if (m instanceof JCMethodDecl md && translated(md.sym)) emitMethod(md, "Utils");
    // Parameters by name (Java keeps them in the preferences).
    line("/// Sets the parameter `name` from text. False: no such parameter or a bad value.");
    line("pub unsafe fn set_parameter(name: &str, value: &str) -> bool {");
    line("    match name {");
    for (String[] p : params)
      line("        \"" + p[0] + "\" => match value.parse::<" + p[1] + ">() { Ok(v) => { " + p[0] + " = v; true } Err(_) => false },");
    line("        _ => false,");
    line("    }");
    line("}");
    line("/// The parameters: name and Rust type, in the order of the Java source.");
    line("pub static PARAMETERS: &[(&str, &str)] = &[");
    for (String[] p : params) line("    (\"" + p[0] + "\", \"" + p[1] + "\"),");
    line("];");
    line("/// The value of the parameter `name` as text.");
    line("pub unsafe fn get_parameter(name: &str) -> Option<String> {");
    line("    Some(match name {");
    for (String[] p : params) line("        \"" + p[0] + "\" => " + p[0] + ".to_string(),");
    line("        _ => return None,");
    line("    })");
    line("}");
    indent--;
    line("}");
  }

  /** Initializer of a static: only constants and other statics that are constants. */
  String staticInit(JCExpression e, Type t) {
    if (e instanceof JCIdent i && i.sym instanceof VarSymbol vs && vs.owner == curClass
        && (vs.flags() & Flags.STATIC) != 0) {
      // another static: copy its initializer
      for (JCTree m : classes.get("Utils").defs)
        if (m instanceof JCVariableDecl v && v.sym == vs && v.init != null) {
          if (v.init.type.constValue() != null) return literal(v.init.type.constValue(), t);
          return staticInit(v.init, t);
        }
    }
    if (e.type.constValue() != null) return literal(e.type.constValue(), t);
    return "/*?*/";
  }

  String arrayConstType(JCNewArray na, Type t) {
    Type el = ((Type.ArrayType) t).elemtype;
    if (el.hasTag(TypeTag.ARRAY)) {
      JCNewArray first = (JCNewArray) na.elems.get(0);
      return "[" + arrayConstType(first, el) + "; " + na.elems.size() + "]";
    }
    return "[" + rtype(el) + "; " + na.elems.size() + "]";
  }

  String arrayConst(JCNewArray na, Type t) {
    Type el = ((Type.ArrayType) t).elemtype;
    StringBuilder sb = new StringBuilder("[");
    for (JCExpression e : na.elems) {
      if (sb.length() > 1) sb.append(", ");
      if (e instanceof JCNewArray inner) sb.append(arrayConst(inner, el));
      else if (e.type.constValue() != null) sb.append(literal(e.type.constValue(), el));
      else sb.append(expr(e, el));
    }
    return sb.append("]").toString();
  }

  // ---- methods -------------------------------------------------------------------------------

  void emitMethod(JCMethodDecl md, String cname) {
    curMethod = md.sym;
    if (md.body == null) return;
    boolean isStatic = (md.sym.flags() & Flags.STATIC) != 0;
    boolean ctor = md.sym.isConstructor();
    inStaticContext = isStatic;
    StringBuilder sig = new StringBuilder();
    String fname = ownMethodName(md.sym);
    // Methods replaced by a hand-written kernel keep their translation as a fallback.
    if (KERNELS.contains(cname + "." + fname)) fname += "__java";
    sig.append("pub unsafe fn ").append(fname).append("(");
    boolean first = true;
    if (!isStatic && !ctor) {
      sig.append("this: JRef<").append(cname).append(">");
      first = false;
    }
    for (JCVariableDecl p : md.params) {
      if (!first) sig.append(", ");
      first = false;
      sig.append("mut ").append(id(p.name.toString())).append(": ").append(rtype(p.sym.type));
    }
    sig.append(")");
    Type ret = md.sym.getReturnType();
    if (ctor) sig.append(" -> JRef<").append(cname).append(">");
    else if (!ret.hasTag(TypeTag.VOID)) sig.append(" -> ").append(rtype(ret));
    sig.append(" {");
    if (md.body.stats.size() <= 2 && !ctor) line("#[inline]");
    line(sig.toString());
    indent++;
    if (ctor) line("let this: JRef<" + cname + "> = JRef::alloc(" + cname + "::__default());");
    for (JCStatement s : md.body.stats) stmt(s);
    if (ctor) line("this");
    else if (!ret.hasTag(TypeTag.VOID)) {
      JCStatement last = md.body.stats.isEmpty() ? null : md.body.stats.last();
      if (!(last instanceof JCReturn)) line("unreachable!()");
    }
    indent--;
    line("}");
    curMethod = null;
  }

  // ---- statements ----------------------------------------------------------------------------

  String newLabel() {
    return "'l" + (labelCounter++);
  }

  void block(JCStatement s) {
    if (s instanceof JCBlock b) {
      for (JCStatement x : b.stats) stmt(x);
    } else stmt(s);
  }

  void stmt(JCStatement s) {
    if (s instanceof JCBlock b) {
      line("{");
      indent++;
      for (JCStatement x : b.stats) stmt(x);
      indent--;
      line("}");
    } else if (s instanceof JCVariableDecl v) {
      String init = v.init == null ? zero(v.sym.type) : expr(v.init, v.sym.type);
      if (v.init != null && needsClone(v.init)) init = cloned(v.init, init);
      line("let mut " + id(v.name.toString()) + ": " + rtype(v.sym.type) + " = " + init + ";");
    } else if (s instanceof JCExpressionStatement es) {
      line(exprStmt(es.expr) + ";");
    } else if (s instanceof JCIf i) {
      line("if " + cond(i.cond) + " {");
      indent++;
      block(i.thenpart);
      indent--;
      JCStatement e = i.elsepart;
      while (e instanceof JCIf ei) {
        line("} else if " + cond(ei.cond) + " {");
        indent++;
        block(ei.thenpart);
        indent--;
        e = ei.elsepart;
      }
      if (e != null) {
        line("} else {");
        indent++;
        block(e);
        indent--;
      }
      line("}");
    } else if (s instanceof JCWhileLoop w) {
      String l = newLabel();
      line(l + ": while " + cond(w.cond) + " {");
      indent++;
      breakables.push(new String[] { "loop", l, "continue " + l });
      block(w.body);
      breakables.pop();
      indent--;
      line("}");
    } else if (s instanceof JCDoWhileLoop d) {
      String l = newLabel(), lc = newLabel();
      line(l + ": loop {");
      indent++;
      line(lc + ": {");
      indent++;
      breakables.push(new String[] { "loop", l, "break " + lc });
      block(d.body);
      breakables.pop();
      indent--;
      line("}");
      line("if !(" + cond(d.cond) + ") { break " + l + "; }");
      indent--;
      line("}");
    } else if (s instanceof JCForLoop f) {
      String l = newLabel(), lc = newLabel();
      line("{");
      indent++;
      for (JCStatement x : f.init) stmt(x);
      line(l + ": loop {");
      indent++;
      if (f.cond != null) line("if !(" + cond(f.cond) + ") { break " + l + "; }");
      line(lc + ": {");
      indent++;
      breakables.push(new String[] { "loop", l, "break " + lc });
      block(f.body);
      breakables.pop();
      indent--;
      line("}");
      for (JCExpressionStatement x : f.step) line(exprStmt(x.expr) + ";");
      indent--;
      line("}");
      indent--;
      line("}");
    } else if (s instanceof JCEnhancedForLoop f) {
      String l = newLabel();
      String it = expr(f.expr, f.expr.type);
      if (!(f.expr instanceof JCMethodInvocation)) it = it + ".clone()";
      line(l + ": for " + id(f.var.name.toString()) + " in " + it + ".into_iter() {");
      indent++;
      line("let mut " + id(f.var.name.toString()) + ": " + rtype(f.var.sym.type) + " = " + id(f.var.name.toString())
          + ";");
      breakables.push(new String[] { "loop", l, "continue " + l });
      block(f.body);
      breakables.pop();
      indent--;
      line("}");
    } else if (s instanceof JCSwitch sw) {
      switchStmt(sw);
    } else if (s instanceof JCReturn r) {
      if (curMethod.isConstructor()) line("return this;");
      else if (r.expr == null) line("return;");
      else {
        String v = expr(r.expr, curMethod.getReturnType());
        if (needsClone(r.expr)) v = cloned(r.expr, v);
        line("return " + v + ";");
      }
    } else if (s instanceof JCBreak b) {
      if (b.label != null) warn(s, "labeled break");
      line("break " + breakables.peek()[1] + ";");
    } else if (s instanceof JCContinue c) {
      if (c.label != null) warn(s, "labeled continue");
      String target = null;
      for (String[] x : breakables)
        if (x[0].equals("loop")) {
          target = x[2];
          break;
        }
      line(target + ";");
    } else if (s instanceof JCSkip) {
      // nothing
    } else if (s instanceof JCSynchronized sy) {
      stmt(sy.body);
    } else if (s instanceof JCThrow) {
      line("panic!(\"java exception\");");
    } else {
      warn(s, "unsupported statement " + s.getClass().getSimpleName());
      line("compile_error!(\"unsupported statement\");");
    }
  }

  static boolean completesNormally(List<JCStatement> stats) {
    if (stats.isEmpty()) return true;
    JCStatement last = stats.get(stats.size() - 1);
    if (last instanceof JCBreak || last instanceof JCReturn || last instanceof JCContinue || last instanceof JCThrow)
      return false;
    if (last instanceof JCBlock b) return completesNormally(b.stats);
    if (last instanceof JCIf i && i.elsepart != null)
      return completesNormally(List.of(i.thenpart)) || completesNormally(List.of(i.elsepart));
    return true;
  }

  void switchStmt(JCSwitch sw) {
    String l = newLabel();
    Type st = sw.selector.type;
    // Group cases: consecutive empty cases share the next non-empty body.
    List<List<JCCase>> groups = new ArrayList<>();
    List<JCCase> cur = new ArrayList<>();
    for (JCCase c : sw.cases) {
      cur.add(c);
      if (!c.stats.isEmpty()) {
        groups.add(cur);
        cur = new ArrayList<>();
      }
    }
    if (!cur.isEmpty()) groups.add(cur);
    boolean fallthrough = false;
    for (int g = 0; g < groups.size() - 1; g++) {
      List<JCCase> grp = groups.get(g);
      if (completesNormally(grp.get(grp.size() - 1).stats)) fallthrough = true;
    }
    boolean defaultNotLast = false;
    for (int g = 0; g < groups.size(); g++)
      for (JCCase c : groups.get(g))
        if (isDefault(c) && g != groups.size() - 1) defaultNotLast = true;
    // Variables declared directly in one case are in scope in later cases in Java.
    breakables.push(new String[] { "switch", l, null });
    line(l + ": {");
    indent++;
    if (!fallthrough && !defaultNotLast) {
      line("match " + expr(sw.selector, st) + " {");
      indent++;
      boolean hasDefault = false;
      for (List<JCCase> grp : groups) {
        StringBuilder pat = new StringBuilder();
        boolean def = false;
        for (JCCase c : grp) {
          if (isDefault(c)) def = true;
          else for (JCExpression lab : labels(c)) {
            if (pat.length() > 0) pat.append(" | ");
            pat.append(literal(lab.type.constValue(), st));
          }
        }
        if (def) {
          hasDefault = true;
          line("_ => {");
        } else line(pat + " => {");
        indent++;
        for (JCStatement x : grp.get(grp.size() - 1).stats) stmt(x);
        indent--;
        line("}");
      }
      if (!hasDefault) line("_ => {}");
      indent--;
      line("}");
    } else {
      // General form with fall-through.
      line("let __v = " + expr(sw.selector, st) + ";");
      StringBuilder any = new StringBuilder();
      for (List<JCCase> grp : groups)
        for (JCCase c : grp)
          if (!isDefault(c)) for (JCExpression lab : labels(c)) {
            if (any.length() > 0) any.append(" || ");
            any.append("__v == ").append(literal(lab.type.constValue(), st));
          }
      line("let __none = !(" + (any.length() == 0 ? "false" : any) + ");");
      line("let mut __m = false;");
      if (defaultNotLast) warn(sw, "switch with default not last: check");
      for (List<JCCase> grp : groups) {
        StringBuilder c2 = new StringBuilder("__m");
        for (JCCase c : grp) {
          if (isDefault(c)) c2.append(" || __none");
          else for (JCExpression lab : labels(c)) c2.append(" || __v == ").append(literal(lab.type.constValue(), st));
        }
        line("if " + c2 + " {");
        indent++;
        line("__m = true;");
        for (JCStatement x : grp.get(grp.size() - 1).stats) stmt(x);
        indent--;
        line("}");
      }
    }
    indent--;
    line("}");
    breakables.pop();
  }

  static boolean isDefault(JCCase c) {
    for (JCCaseLabel l : c.labels) if (l instanceof JCDefaultCaseLabel) return true;
    return false;
  }

  static List<JCExpression> labels(JCCase c) {
    List<JCExpression> r = new ArrayList<>();
    for (JCCaseLabel l : c.labels) if (l instanceof JCConstantCaseLabel cl) r.add(cl.expr);
    return r;
  }

  // ---- expressions ---------------------------------------------------------------------------

  static JCExpression strip(JCExpression e) {
    while (e instanceof JCParens p) e = p.expr;
    return e;
  }

  String cond(JCExpression e) {
    return expr(strip(e), e.type);
  }

  /** True when the expression reads an existing array/string variable (so Rust must clone it). */
  boolean needsClone(JCExpression e) {
    e = strip(e);
    Type t = e.type;
    if (t == null) return false;
    boolean heap = t.hasTag(TypeTag.ARRAY) || isString(t);
    if (!heap) return false;
    return e instanceof JCIdent || e instanceof JCFieldAccess || e instanceof JCArrayAccess;
  }

  String cloned(JCExpression e, String s) {
    if (e.type.hasTag(TypeTag.ARRAY)) warn(e, "array copied by value (Java aliases it)");
    return s + ".clone()";
  }

  /** An expression used as a statement. */
  String exprStmt(JCExpression e) {
    e = strip(e);
    if (e instanceof JCAssign a) return assign(a, false);
    if (e instanceof JCAssignOp a) return assignOp(a, false);
    if (e instanceof JCUnary u && isIncDec(u)) return incDec(u, false);
    return expr(e, e.type);
  }

  static boolean isIncDec(JCUnary u) {
    return switch (u.getTag()) {
      case PREINC, PREDEC, POSTINC, POSTDEC -> true;
      default -> false;
    };
  }

  /** Translate e, converting the result to the target type where Java would do so implicitly. */
  String expr(JCExpression e, Type target) {
    Object cv = e.type == null ? null : e.type.constValue();
    if (cv != null && !(strip(e) instanceof JCAssign)) {
      Type lt = (target != null && (target.isPrimitive() || isString(target))) ? target : e.type;
      if (cv instanceof String) return "JStr::lit(" + strLit((String) cv) + ")";
      return literal(cv, lt);
    }
    String s = expr0(e);
    return convert(s, e.type, target);
  }

  String convert(String s, Type from, Type to) {
    if (to == null || from == null) return s;
    if (from.isPrimitive() && to.isPrimitive() && from.getTag() != to.getTag() && !to.hasTag(TypeTag.VOID)
        && !from.hasTag(TypeTag.BOOLEAN))
      return "(" + s + " as " + rtype(to) + ")";
    if (isRef(from) && isVal(to) && qname(from).equals("biogenesis.Organism"))
      return "(*" + s + ".p()).__super"; // Organism used as a Rectangle
    if (isNull(from)) return zero(to);
    return s;
  }

  String literal(Object v, Type t) {
    switch (t.getTag()) {
      case INT: return "(" + num(v).intValue() + "i32)";
      case LONG: return "(" + num(v).longValue() + "i64)";
      case SHORT: return "(" + num(v).shortValue() + "i16)";
      case BYTE: return "(" + num(v).byteValue() + "i8)";
      case CHAR: return "(" + (num(v).intValue() & 0xFFFF) + "u16)";
      case BOOLEAN:
        if (v instanceof Boolean b) return b.toString();
        return num(v).intValue() != 0 ? "true" : "false";
      case DOUBLE: {
        double d = num(v).doubleValue();
        if (Double.isNaN(d)) return "f64::NAN";
        if (Double.isInfinite(d)) return d > 0 ? "f64::INFINITY" : "f64::NEG_INFINITY";
        return "(" + Double.toString(d) + "f64)";
      }
      case FLOAT: {
        float d = num(v).floatValue();
        return "(" + Float.toString(d) + "f32)";
      }
      default:
        if (v instanceof String s) return "JStr::lit(" + strLit(s) + ")";
        return "/*?lit*/";
    }
  }

  static Number num(Object v) {
    if (v instanceof Character c) return (int) c.charValue();
    if (v instanceof Boolean b) return b ? 1 : 0;
    return (Number) v;
  }

  static String strLit(String s) {
    StringBuilder sb = new StringBuilder("\"");
    for (char c : s.toCharArray()) {
      if (c == '"' || c == '\\') sb.append('\\').append(c);
      else if (c >= 32 && c < 127) sb.append(c);
      else sb.append("\\u{").append(Integer.toHexString(c)).append("}");
    }
    return sb.append("\"").toString();
  }

  String thisPlace() {
    return "(*this.0)";
  }

  /** The Rust place of a field of one of our classes, given the receiver expression (null = this). */
  String fieldPlace(JCExpression recv, VarSymbol f) {
    String owner = f.owner.getQualifiedName().toString();
    String base;
    Type rt = recv == null ? curClass.type : recv.type;
    if (recv == null || isThis(recv)) base = thisPlace();
    else if (isRef(rt)) base = "(*" + expr(recv, rt) + ".p())";
    else base = expr(recv, rt);
    String n = f.name.toString();
    if (isRef(rt) || recv == null) {
      String rq = qname(rt);
      if (rq.equals("biogenesis.World")) return null; // handled by caller (getter)
      if (VAL.containsKey(owner)) return base + ".__super." + id(n); // Rectangle fields of Organism
      return base + "." + id(n);
    }
    return base + "." + id(n);
  }

  static boolean isThis(JCExpression e) {
    e = strip(e);
    return e instanceof JCIdent i && i.name.toString().equals("this");
  }

  /** Packed per-segment array field of Organism, or null. */
  String packedGroup(Symbol s) {
    if (s instanceof VarSymbol v && v.owner.getQualifiedName().toString().equals("biogenesis.Organism")
        && PACKED.containsKey(v.name.toString()))
      return PACKED.get(v.name.toString());
    return null;
  }

  static String groupField(String g) {
    return g.equals("OrganismSeg") ? "__seg" : g.equals("OrganismShape") ? "__shape" : "__react";
  }

  String recvBase(JCExpression arr) {
    // arr is an identifier or field access naming an Organism array field
    arr = strip(arr);
    if (arr instanceof JCIdent) return thisPlace();
    JCFieldAccess fa = (JCFieldAccess) arr;
    if (isThis(fa.selected)) return thisPlace();
    return "(*" + expr(fa.selected, fa.selected.type) + ".p())";
  }

  String expr0(JCExpression e) {
    if (e instanceof JCParens p) return "(" + expr(p.expr, p.type) + ")";
    if (e instanceof JCLiteral l) {
      if (l.type.hasTag(TypeTag.BOT)) return "JRef::null()";
      return literal(l.value, l.type);
    }
    if (e instanceof JCIdent i) return ident(i);
    if (e instanceof JCFieldAccess f) return fieldAccess(f);
    if (e instanceof JCArrayAccess a) return arrayAccess(a);
    if (e instanceof JCMethodInvocation m) return call(m);
    if (e instanceof JCBinary b) return binary(b);
    if (e instanceof JCUnary u) return unary(u);
    if (e instanceof JCAssign a) return assign(a, true);
    if (e instanceof JCAssignOp a) return assignOp(a, true);
    if (e instanceof JCConditional c)
      return "(if " + cond(c.cond) + " { " + expr(c.truepart, c.type) + " } else { " + expr(c.falsepart, c.type)
          + " })";
    if (e instanceof JCTypeCast c) {
      Type from = c.expr.type, to = c.type;
      if (from.isPrimitive() && to.isPrimitive()) {
        if (from.getTag() == to.getTag()) return expr(c.expr, from);
        return "(" + expr(c.expr, from) + " as " + rtype(to) + ")";
      }
      return expr(c.expr, to);
    }
    if (e instanceof JCNewClass n) return newClass(n);
    if (e instanceof JCNewArray n) return newArray(n);
    warn(e, "unsupported expression " + e.getClass().getSimpleName());
    return "compile_error!(\"unsupported expression\")";
  }

  String ident(JCIdent i) {
    Symbol s = i.sym;
    String n = i.name.toString();
    if (n.equals("this")) return "this";
    if (s instanceof VarSymbol v) {
      if (v.owner instanceof MethodSymbol) return id(n); // local or parameter
      if ((v.flags() & Flags.STATIC) != 0) return staticField(v);
      String g = packedGroup(v);
      if (g != null) {
        warn(i, "packed array used as a whole");
        return "compile_error!(\"packed array " + n + " used as a whole\")";
      }
      return fieldPlace(null, v);
    }
    warn(i, "identifier is not a variable");
    return id(n);
  }

  String staticField(VarSymbol v) {
    String owner = v.owner.getSimpleName().toString();
    String oq = v.owner.getQualifiedName().toString();
    String n = v.name.toString();
    if (oq.equals("biogenesis.Utils")) {
      if (n.equals("random")) return "rng()";
      return "Utils::" + id(n);
    }
    if (VAL.containsKey(oq)) return VAL.get(oq) + "::" + n;
    return owner + "::" + id(n);
  }

  String fieldAccess(JCFieldAccess f) {
    Symbol s = f.sym;
    String n = f.name.toString();
    if (s instanceof VarSymbol v) {
      if ((v.flags() & Flags.STATIC) != 0) return staticField(v);
      Type rt = f.selected.type;
      if (rt.hasTag(TypeTag.ARRAY) && n.equals("length")) {
        JCExpression arr = strip(f.selected);
        String g = packedGroup(TreeInfo.symbol(arr));
        if (g != null) return "(" + recvBase(arr) + "." + groupField(g) + ".len() as i32)";
        return "(" + expr(f.selected, rt) + ".len() as i32)";
      }
      if (isRef(rt) && qname(rt).equals("biogenesis.World")) {
        return "World::get_" + n + "(" + expr(f.selected, rt) + ")";
      }
      String g = packedGroup(v);
      if (g != null) {
        warn(f, "packed array used as a whole");
        return "compile_error!(\"packed array " + n + " used as a whole\")";
      }
      return fieldPlace(f.selected, v);
    }
    warn(f, "field access is not a variable");
    return "compile_error!(\"field access\")";
  }

  String index(JCExpression idx) {
    Object cv = idx.type.constValue();
    if (cv != null) return String.valueOf(num(cv).intValue());
    return "(" + expr(idx, idx.type) + ") as usize";
  }

  String arrayAccess(JCArrayAccess a) {
    JCExpression arr = strip(a.indexed);
    Symbol s = (arr instanceof JCIdent || arr instanceof JCFieldAccess) ? TreeInfo.symbol(arr) : null;
    String g = packedGroup(s);
    if (g != null) return recvBase(arr) + "." + groupField(g) + "[" + index(a.index) + "]." + s.name;
    return expr(a.indexed, a.indexed.type) + "[" + index(a.index) + "]";
  }

  String args(MethodSymbol m, List<JCExpression> args) {
    StringBuilder sb = new StringBuilder();
    int k = 0;
    for (JCExpression a : args) {
      if (sb.length() > 0) sb.append(", ");
      Type pt = k < m.params().size() ? m.params().get(k).type : a.type;
      String v = expr(a, pt);
      if (needsClone(a)) v = cloned(a, v);
      sb.append(v);
      k++;
    }
    return sb.toString();
  }

  String call(JCMethodInvocation m) {
    MethodSymbol ms = (MethodSymbol) TreeInfo.symbol(m.meth);
    String oq = ms.owner.getQualifiedName().toString();
    String on = ms.owner.getSimpleName().toString();
    String n = ms.getSimpleName().toString();
    boolean isStatic = (ms.flags() & Flags.STATIC) != 0;
    JCExpression recv = m.meth instanceof JCFieldAccess fa ? fa.selected : null;
    Type recvType = recv == null ? curClass.type : recv.type;
    String a = args(ms, m.args);

    // super(...) / this(...) constructor calls
    if (m.meth instanceof JCIdent id0 && (id0.name.toString().equals("super") || id0.name.toString().equals("this"))) {
      if (id0.name.toString().equals("super")) return "{}";
      warn(m, "this(...) constructor call");
      return "compile_error!(\"this() call\")";
    }

    // Our own classes.
    if (oq.startsWith("biogenesis.") && (REF.contains(oq) || oq.equals("biogenesis.Utils"))) {
      String fn = (oq.equals("biogenesis.Utils") ? "Utils" : on) + "::" + ownMethodName(ms);
      if (isStatic) return fn + "(" + a + ")";
      String r;
      if (recv == null || isThis(recv)) r = "this";
      else r = expr(recv, recv.type) + ".nn()";
      return fn + "(" + r + (a.isEmpty() ? "" : ", " + a) + ")";
    }
    String mangled = n + "_" + codes(ms);
    // java.util.Random
    if (oq.equals("java.util.Random")) return expr(recv, recv.type) + "." + mangled + "(" + a + ")";
    // Static JDK methods.
    if (isStatic) {
      if (oq.equals("java.lang.Math") || oq.equals("java.lang.StrictMath")) return "jmath::" + mangled + "(" + a + ")";
      return "jlang::" + on + "_" + mangled + "(" + a + ")";
    }
    // Strings.
    if (oq.equals("java.lang.String")) return expr(recv, recv.type) + "." + mangled + "(" + a + ")";
    // Value classes (Rectangle, Line2D, ...), including Rectangle methods inherited by Organism.
    if (VAL.containsKey(oq) || isVal(recvType)) {
      String r;
      if (recv == null || isThis(recv)) r = thisPlace() + ".__super";
      else if (isRef(recvType)) r = "(*" + expr(recv, recvType) + ".p()).__super";
      else r = expr(recv, recvType);
      // A Rectangle mutator called on an Organism: keep the collision grid's mirror in step.
      if (r.endsWith(".__super") && n.matches("(set|translate|grow|add|reshape|resize|move).*"))
        return "{ " + r + "." + mangled + "(" + a + "); crate::grid::rect_changed("
            + (recv == null || isThis(recv) ? "this" : expr(recv, recvType)) + ") }";
      return r + "." + mangled + "(" + a + ")";
    }
    if (oq.equals("java.lang.Object") && n.equals("equals") && recv != null)
      return "(" + expr(recv, recvType) + " == " + a + ")";
    // Anything else: stubs written by hand.
    String r = recv == null ? "this" : expr(recv, recvType);
    return on + "::" + mangled + "(" + r + (a.isEmpty() ? "" : ", " + a) + ")";
  }

  String newClass(JCNewClass n) {
    MethodSymbol ms = (MethodSymbol) n.constructor;
    Type t = n.type;
    String a = args(ms, n.args);
    if (isRef(t)) return t.tsym.getSimpleName() + "::new_" + codes(ms) + "(" + a + ")";
    if (isVal(t)) return VAL.get(qname(t)) + "::new_" + codes(ms) + "(" + a + ")";
    warn(n, "new of unknown class");
    return t.tsym.getSimpleName() + "::new_" + codes(ms) + "(" + a + ")";
  }

  String newArray(JCNewArray n) {
    Type el = ((Type.ArrayType) n.type).elemtype;
    if (n.elems != null) {
      StringBuilder sb = new StringBuilder("vec![");
      for (JCExpression x : n.elems) {
        if (sb.length() > 5) sb.append(", ");
        sb.append(expr(x, el));
      }
      return sb.append("]").toString();
    }
    if (n.dims.size() != 1) warn(n, "multi-dimensional new");
    return "vec![" + zero(el) + "; (" + expr(n.dims.get(0), n.dims.get(0).type) + ") as usize]";
  }

  String binary(JCBinary b) {
    OperatorSymbol op = b.operator;
    Type lt = op.type.getParameterTypes().get(0), rt = op.type.getParameterTypes().get(1);
    JCTree.Tag tag = b.getTag();
    // String concatenation
    if (isString(b.type) && tag == JCTree.Tag.PLUS)
      return "JStr::concat(&" + toJStr(b.lhs) + ", &" + toJStr(b.rhs) + ")";
    // Reference comparison
    if (!lt.isPrimitive() && (tag == JCTree.Tag.EQ || tag == JCTree.Tag.NE)) {
      String r;
      if (isNull(b.rhs.type)) r = expr(b.lhs, b.lhs.type) + ".is_null()";
      else if (isNull(b.lhs.type)) r = expr(b.rhs, b.rhs.type) + ".is_null()";
      else {
        if (isVal(b.lhs.type) || isString(b.lhs.type)) warn(b, "reference comparison of values");
        r = "(" + expr(b.lhs, b.lhs.type) + " == " + expr(b.rhs, b.rhs.type) + ")";
        return tag == JCTree.Tag.EQ ? r : "(!" + r + ")";
      }
      return tag == JCTree.Tag.EQ ? r : "(!" + r + ")";
    }
    String l = expr(b.lhs, lt), r = expr(b.rhs, rt);
    boolean integral = lt.hasTag(TypeTag.INT) || lt.hasTag(TypeTag.LONG);
    switch (tag) {
      case PLUS: return "(" + l + " + " + r + ")";
      case MINUS: return "(" + l + " - " + r + ")";
      case MUL: return "(" + l + " * " + r + ")";
      case DIV: return integral ? "jdiv(" + l + ", " + r + ")" : "(" + l + " / " + r + ")";
      case MOD: return integral ? "jrem(" + l + ", " + r + ")" : "(" + l + " % " + r + ")";
      case AND: return "(" + l + " && " + r + ")";
      case OR: return "(" + l + " || " + r + ")";
      case BITAND: return "(" + l + " & " + r + ")";
      case BITOR: return "(" + l + " | " + r + ")";
      case BITXOR: return "(" + l + " ^ " + r + ")";
      case SL: return l + ".wrapping_shl(" + r + " as u32)";
      case SR: return l + ".wrapping_shr(" + r + " as u32)";
      case USR:
        return lt.hasTag(TypeTag.INT) ? "((" + l + " as u32).wrapping_shr(" + r + " as u32) as i32)"
            : "((" + l + " as u64).wrapping_shr(" + r + " as u32) as i64)";
      case EQ: return "(" + l + " == " + r + ")";
      case NE: return "(" + l + " != " + r + ")";
      case LT: return "(" + l + " < " + r + ")";
      case GT: return "(" + l + " > " + r + ")";
      case LE: return "(" + l + " <= " + r + ")";
      case GE: return "(" + l + " >= " + r + ")";
      default:
        warn(b, "unsupported binary operator");
        return "compile_error!(\"binary\")";
    }
  }

  String toJStr(JCExpression e) {
    Type t = e.type;
    if (isString(t)) return expr(e, t);
    if (t.hasTag(TypeTag.CHAR)) return "JStr::from_char(" + expr(e, t) + ")";
    if (t.hasTag(TypeTag.INT)) return "JStr::from_int(" + expr(e, t) + ")";
    warn(e, "string concatenation of " + t);
    return "compile_error!(\"concat\")";
  }

  String unary(JCUnary u) {
    if (isIncDec(u)) return incDec(u, true);
    Type at = u.operator.type.getParameterTypes().get(0);
    String a = expr(u.arg, at);
    switch (u.getTag()) {
      case NEG: return at.hasTag(TypeTag.INT) || at.hasTag(TypeTag.LONG) ? a + ".wrapping_neg()" : "(-" + a + ")";
      case POS: return a;
      case NOT: return "(!" + a + ")";
      case COMPL: return "(!" + a + ")";
      default:
        warn(u, "unsupported unary operator");
        return "compile_error!(\"unary\")";
    }
  }

  /** True if evaluating the place twice could differ from evaluating it once. */
  boolean impure(JCExpression e) {
    e = strip(e);
    if (e instanceof JCIdent || e instanceof JCLiteral) return false;
    if (e instanceof JCFieldAccess f) return impure(f.selected);
    if (e instanceof JCArrayAccess a) return impure(a.indexed) || impure(a.index);
    if (e instanceof JCBinary b) return impure(b.lhs) || impure(b.rhs);
    if (e instanceof JCUnary u) return isIncDec(u) || impure(u.arg);
    if (e instanceof JCTypeCast c) return impure(c.expr);
    if (e instanceof JCMethodInvocation m) {
      // simple getters are pure
      MethodSymbol ms = (MethodSymbol) TreeInfo.symbol(m.meth);
      String n = ms.getSimpleName().toString();
      if (!(n.startsWith("get") || n.equals("length"))) return true;
      for (JCExpression a : m.args) if (impure(a)) return true;
      if (m.meth instanceof JCFieldAccess fa) return impure(fa.selected);
      return false;
    }
    return true;
  }

  String place(JCExpression lhs) {
    lhs = strip(lhs);
    if (lhs instanceof JCFieldAccess f && f.sym instanceof VarSymbol v && (v.flags() & Flags.STATIC) == 0
        && isRef(f.selected.type) && qname(f.selected.type).equals("biogenesis.World")) {
      warn(lhs, "write to a World field");
      return "(*" + expr(f.selected, f.selected.type) + ".p())." + f.name;
    }
    return expr0(lhs);
  }

  String incDec(JCUnary u, boolean value) {
    Type t = u.arg.type;
    if (impure(u.arg)) warn(u, "++/-- on impure place");
    String p = place(u.arg);
    String one = literal(1, t);
    boolean inc = u.getTag() == JCTree.Tag.PREINC || u.getTag() == JCTree.Tag.POSTINC;
    boolean post = u.getTag() == JCTree.Tag.POSTINC || u.getTag() == JCTree.Tag.POSTDEC;
    String upd = p + (inc ? " += " : " -= ") + one;
    if (!value) return upd;
    if (post) return "{ let __o = " + p + "; " + upd + "; __o }";
    return "{ " + upd + "; " + p + " }";
  }

  String assign(JCAssign a, boolean value) {
    JCExpression lhs = strip(a.lhs);
    Type lt = lhs.type;
    // Whole packed array assigned: `x1 = new int[n]`
    Symbol s = (lhs instanceof JCIdent || lhs instanceof JCFieldAccess) ? TreeInfo.symbol(lhs) : null;
    String g = packedGroup(s);
    if (g != null) {
      JCExpression rhs = strip(a.rhs);
      if (rhs instanceof JCNewArray na && na.elems == null && na.dims.size() == 1) {
        if (value) warn(a, "packed new used as value");
        String zero = zero(((Type.ArrayType) lt).elemtype);
        return "pack_new!(" + recvBase(lhs) + "." + groupField(g) + ", " + g + ", " + s.name + ", "
            + expr(na.dims.get(0), na.dims.get(0).type) + ", " + zero + ")";
      }
      warn(a, "packed array assigned from something other than new");
      return "compile_error!(\"packed array assignment\")";
    }
    String r = expr(a.rhs, lt);
    if (needsClone(a.rhs)) r = cloned(a.rhs, r);
    String p = place(lhs);
    if (!value) return p + " = " + r;
    if (impure(lhs)) warn(a, "assignment value with impure place");
    return "{ let __v = " + r + "; " + p + " = __v" + (lt.hasTag(TypeTag.ARRAY) || isString(lt) ? ".clone()" : "")
        + "; __v }";
  }

  String assignOp(JCAssignOp a, boolean value) {
    JCExpression lhs = strip(a.lhs);
    Type lt = lhs.type;
    OperatorSymbol op = a.operator;
    Type pl = op.type.getParameterTypes().get(0), pr = op.type.getParameterTypes().get(1);
    if (impure(lhs)) warn(a, "compound assignment on impure place");
    String p = place(lhs);
    String res;
    JCTree.Tag tag = a.getTag();
    if (isString(lt)) {
      res = p + " = JStr::concat(&" + p + ", &" + toJStr(a.rhs) + ")";
    } else {
      String l = convert(p, lt, pl), r = expr(a.rhs, pr);
      boolean integral = pl.hasTag(TypeTag.INT) || pl.hasTag(TypeTag.LONG);
      String v;
      switch (tag) {
        case PLUS_ASG: v = "(" + l + " + " + r + ")"; break;
        case MINUS_ASG: v = "(" + l + " - " + r + ")"; break;
        case MUL_ASG: v = "(" + l + " * " + r + ")"; break;
        case DIV_ASG: v = integral ? "jdiv(" + l + ", " + r + ")" : "(" + l + " / " + r + ")"; break;
        case MOD_ASG: v = integral ? "jrem(" + l + ", " + r + ")" : "(" + l + " % " + r + ")"; break;
        case BITAND_ASG: v = "(" + l + " & " + r + ")"; break;
        case BITOR_ASG: v = "(" + l + " | " + r + ")"; break;
        case BITXOR_ASG: v = "(" + l + " ^ " + r + ")"; break;
        case SL_ASG: v = l + ".wrapping_shl(" + r + " as u32)"; break;
        case SR_ASG: v = l + ".wrapping_shr(" + r + " as u32)"; break;
        default:
          warn(a, "unsupported compound assignment");
          v = "compile_error!(\"assignop\")";
      }
      boolean simple = lt.getTag() == pl.getTag()
          && (tag == JCTree.Tag.PLUS_ASG || tag == JCTree.Tag.MINUS_ASG || tag == JCTree.Tag.MUL_ASG
              || (tag == JCTree.Tag.DIV_ASG && !integral));
      if (simple) {
        String o = tag == JCTree.Tag.PLUS_ASG ? "+=" : tag == JCTree.Tag.MINUS_ASG ? "-=" : tag == JCTree.Tag.MUL_ASG ? "*=" : "/=";
        // `a op= b` reads a after evaluating b in Rust only for primitives: same result as Java
        // unless b changes a, which the impure check above reports.
        res = p + " " + o + " " + r;
      } else {
        res = p + " = " + convert(v, pl.hasTag(TypeTag.BOOLEAN) ? lt : pl, lt);
      }
    }
    if (!value) return res;
    return "{ " + res + "; " + p + " }";
  }
}
