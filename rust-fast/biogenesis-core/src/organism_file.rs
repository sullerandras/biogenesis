//! Organism files (`.bgg`): a genetic code in the Java program's XML format, so organisms
//! can be exchanged with the Java version (same DTD, same attributes, same value checks).
use crate::gen::{Gene, GeneticCode, Utils};
use crate::rt::{Color, JRef};

/// The XML declaration and DTD the Java program writes (and validates against).
const HEADER: &str = include_str!("organism_dtd.txt");

fn colors() -> [(&'static str, Color); 51] {
    #[rustfmt::skip]
    let t = [
        ("green", Color::GREEN), ("forest", Utils::ColorFOREST), ("ivy", Utils::ColorIVY),
        ("spring", Utils::ColorSPRING), ("summer", Utils::ColorSUMMER), ("lime", Utils::ColorLIME),
        ("leaf", Utils::ColorLEAF), ("c4", Utils::ColorC4), ("jade", Utils::ColorJADE),
        ("grass", Utils::ColorGRASS), ("bark", Utils::ColorBARK), ("purple", Utils::ColorPURPLE),
        ("plankton", Utils::ColorPLANKTON), ("red", Color::RED), ("fire", Utils::ColorFIRE),
        ("orange", Color::ORANGE), ("maroon", Utils::ColorMAROON), ("crimson", Utils::ColorCRIMSON),
        ("pink", Color::PINK), ("cream", Utils::ColorCREAM), ("silver", Color::LIGHT_GRAY),
        ("spike", Utils::ColorSPIKE), ("lilac", Utils::ColorLILAC), ("gray", Color::GRAY),
        ("violet", Utils::ColorVIOLET), ("olive", Utils::ColorOLIVE), ("sky", Utils::ColorSKY),
        ("blue", Color::BLUE), ("ochre", Utils::ColorOCHRE), ("fallow", Utils::ColorFALLOW),
        ("spore", Utils::ColorSPORE), ("white", Color::WHITE), ("plague", Utils::ColorPLAGUE),
        ("coral", Utils::ColorCORAL), ("mint", Utils::ColorMINT), ("lavender", Utils::ColorLAVENDER),
        ("magenta", Color::MAGENTA), ("rose", Utils::ColorROSE), ("cyan", Color::CYAN),
        ("teal", Utils::ColorTEAL), ("drift", Utils::ColorDRIFT), ("spin", Utils::ColorSPIN),
        ("yellow", Color::YELLOW), ("auburn", Utils::ColorAUBURN), ("indigo", Utils::ColorINDIGO),
        ("blond", Utils::ColorBLOND), ("flower", Utils::ColorFLOWER), ("darkgray", Color::DARK_GRAY),
        ("gold", Utils::ColorGOLD), ("dark", Utils::ColorDARK), ("eye", Utils::ColorEYE),
    ];
    t
}

/// The reaction attributes of a gene, in the order the Java program writes them.
macro_rules! gene_reactions {
    ($m:ident) => {
        $m!(
            _redreaction, _greenreaction, _bluereaction, _plaguereaction, _scourgereaction, _whitereaction,
            _grayreaction, _silverreaction, _defaultreaction, _consumerreaction, _plantreaction, _magentareaction,
            _rosereaction, _pinkreaction, _coralreaction, _orangereaction, _barkreaction, _ivyreaction,
            _violetreaction, _virusreaction, _maroonreaction, _crimsonreaction, _olivereaction, _mintreaction,
            _lavenderreaction, _creamreaction, _spikereaction, _fallowreaction, _lightbluereaction, _ochrereaction,
            _skyreaction, _lilacreaction, _firereaction, _lightbrownreaction, _greenbrownreaction, _brownreaction,
            _icereaction, _brokenreaction, _sickreaction, _friendreaction
        )
    };
}

/// Integer attributes of a genetic code: (attribute, field, min, max).
macro_rules! code_ints {
    ($m:ident) => {
        $m!(
            (symmetry, _symmetry, 1, 8), (hox, _hox, 1, 4), (mutationrate, _mutationrate, 0, 10000),
            (clonerate, _clonerate, 0, 100), (activity, _activity, 0, 4), (modifiesmaroon, _modifiesmaroon, 0, 10),
            (modifiescream, _modifiescream, 1, 3), (modifiescrimson, _modifiescrimson, 0, 3),
            (modifiesfallow, _modifiesfallow, 1, 4), (modifiesspore, _modifiesspore, 1, 12),
            (adaptspore, _adaptspore, 1, 70), (modifiesblack, _modifiesblack, 1, 6), (adaptblack, _adaptblack, 1, 25)
        )
    };
}
macro_rules! code_doubles {
    ($m:ident) => {
        $m!((homeX, _homeX), (homeY, _homeY), (base1X, _base1X), (base1Y, _base1Y), (base2X, _base2X), (base2Y, _base2Y))
    };
}
macro_rules! code_bools {
    ($m:ident) => {
        $m!(
            (plague, _plague), (disperse, _disperseChildren), (generation, _generationBattle),
            (sibling, _siblingBattle), (altruist, _altruist), (familial, _familial), (social, _social),
            (peaceful, _peaceful), (passive, _passive), (clockwise, _clockwise), (modifiesdrift, _modifiesdrift),
            (modifiespink, _modifiespink), (modifieslilac, _modifieslilac), (modifiessky, _modifiessky),
            (modifiesleaf, _modifiesleaf), (hox4boost, _hox4boost), (selfish, _selfish)
        )
    };
}

fn yes_no(b: bool) -> &'static str {
    if b {
        "yes"
    } else {
        "no"
    }
}

/// The genetic code as the text of a `.bgg` file.
pub unsafe fn write_genetic_code(code: JRef<GeneticCode>) -> String {
    use std::fmt::Write;
    let c = &*code.p();
    let mut s = String::from(HEADER);
    // Attribute order as in the Java program (any order is valid XML).
    let _ = write!(s, "<genetic_code symmetry=\"{}\" hox=\"{}\" mutationrate=\"{}\" clonerate=\"{}\"", c._symmetry, c._hox, c._mutationrate, c._clonerate);
    macro_rules! doubles { ($(($a:ident, $f:ident)),*) => { $( let _ = write!(s, " {}=\"{:?}\"", stringify!($a), c.$f); )* } }
    code_doubles!(doubles);
    let _ = write!(
        s,
        " activity=\"{}\" modifiesmaroon=\"{}\" modifiescream=\"{}\" modifiescrimson=\"{}\" modifiesfallow=\"{}\" \
         modifiesspore=\"{}\" adaptspore=\"{}\" modifiesblack=\"{}\" adaptblack=\"{}\" mirror=\"{}\"",
        c._activity,
        c._modifiesmaroon,
        c._modifiescream,
        c._modifiescrimson,
        c._modifiesfallow,
        c._modifiesspore,
        c._adaptspore,
        c._modifiesblack,
        c._adaptblack,
        yes_no(c._mirror != 0)
    );
    macro_rules! bools { ($(($a:ident, $f:ident)),*) => { $( let _ = write!(s, " {}=\"{}\"", stringify!($a), yes_no(c.$f)); )* } }
    code_bools!(bools);
    s.push_str(">\n");
    let table = colors();
    for g in &c._genes {
        let g = &*g.p();
        let color = table.iter().find(|(_, col)| *col == g._color).map_or("", |(n, _)| *n);
        let _ = write!(
            s,
            "\t<gene length=\"{:?}\" theta=\"{:?}\" color=\"{}\" branch=\"{}\" stack=\"{}\" fold=\"{}\" chiral=\"{}\" radial=\"{}\"",
            g._length, g._theta, color, g._branch, g._stack, g._fold, g._chiral, g._radial
        );
        macro_rules! reactions { ($($f:ident),*) => { $( let _ = write!(s, " {}=\"{}\"", &stringify!($f)[1..], g.$f); )* } }
        gene_reactions!(reactions);
        s.push_str("/>\n");
    }
    s.push_str("</genetic_code>\n");
    s
}

/// The attributes of the tag starting at `text` (just after the tag name).
/// Returns them and the rest of the text after the tag's `>`.
fn attributes(mut text: &str) -> Result<(Vec<(&str, &str)>, &str), String> {
    let mut out = Vec::new();
    loop {
        text = text.trim_start();
        if let Some(rest) = text.strip_prefix("/>").or_else(|| text.strip_prefix('>')) {
            return Ok((out, rest));
        }
        let eq = text.find('=').ok_or("damaged tag")?;
        let name = text[..eq].trim();
        let rest = text[eq + 1..].trim_start();
        let quote = rest.chars().next().filter(|c| *c == '"' || *c == '\'').ok_or("damaged attribute")?;
        let end = rest[1..].find(quote).ok_or("damaged attribute")?;
        out.push((name, &rest[1..1 + end]));
        text = &rest[end + 2..];
    }
}

fn get<'a>(attrs: &[(&str, &'a str)], name: &str) -> Result<&'a str, String> {
    attrs.iter().find(|(n, _)| *n == name).map(|(_, v)| *v).ok_or_else(|| format!("{name} is missing."))
}

fn bad(name: &str) -> String {
    let mut n = name.to_string();
    n[..1].make_ascii_uppercase();
    format!("{n} has not an allowed value.")
}

/// Reads the text of a `.bgg` file. The new genetic code belongs to no organism yet.
pub unsafe fn parse_genetic_code(text: &str) -> Result<JRef<GeneticCode>, String> {
    let start = text.find("<genetic_code").ok_or("This file does not contain a genetic_code.")?;
    let (attrs, mut rest) = attributes(&text[start + "<genetic_code".len()..])?;
    let mut c = GeneticCode::__default();
    macro_rules! ints { ($(($a:ident, $f:ident, $lo:expr, $hi:expr)),*) => { $(
        let v: i32 = get(&attrs, stringify!($a))?.parse().map_err(|_| bad(stringify!($a)))?;
        if v < $lo || v > $hi { return Err(bad(stringify!($a))); }
        c.$f = v;
    )* } }
    code_ints!(ints);
    macro_rules! doubles { ($(($a:ident, $f:ident)),*) => { $(
        let v: f64 = get(&attrs, stringify!($a))?.trim().parse().map_err(|_| bad(stringify!($a)))?;
        if !(v >= -1.0 && v <= 100.0) { return Err(bad(stringify!($a))); }
        c.$f = v;
    )* } }
    code_doubles!(doubles);
    let flag = |name: &str| match get(&attrs, name)? {
        "yes" => Ok(true),
        "no" => Ok(false),
        _ => Err(bad(name)),
    };
    c._mirror = flag("mirror")? as i32;
    macro_rules! bools { ($(($a:ident, $f:ident)),*) => { $( c.$f = flag(stringify!($a))?; )* } }
    code_bools!(bools);
    // The DTD only allows these values.
    if ![0, 2, 4].contains(&c._activity) {
        return Err(bad("activity"));
    }

    let table = colors();
    let mut genes: Vec<Gene> = Vec::new();
    while let Some(p) = rest.find('<') {
        let tag = &rest[p + 1..];
        if tag.starts_with("/genetic_code") {
            break;
        }
        if tag.starts_with("!--") {
            rest = &tag[tag.find("-->").ok_or("damaged comment")? + 3..];
            continue;
        }
        let name_end = tag.find(|ch: char| ch.is_whitespace() || ch == '>' || ch == '/').unwrap_or(tag.len());
        if &tag[..name_end] != "gene" {
            return Err(format!("Parse error. {} found but gene expected.", &tag[..name_end]));
        }
        let (ga, after) = attributes(&tag[name_end..])?;
        rest = after;
        let mut g = Gene::__default();
        let err = "Attributes length and theta and reactions do not exist or have not an allowed value.";
        let num = |n: &str| -> Result<i32, String> { get(&ga, n).and_then(|v| v.parse().map_err(|_| err.to_string())).map_err(|_| err.to_string()) };
        let dbl = |n: &str| -> Result<f64, String> { get(&ga, n).and_then(|v| v.trim().parse().map_err(|_| err.to_string())).map_err(|_| err.to_string()) };
        g._length = dbl("length")?;
        g._theta = dbl("theta")?;
        g._branch = num("branch")?;
        g._stack = num("stack")?;
        g._fold = num("fold")?;
        g._chiral = num("chiral")?;
        g._radial = num("radial")?;
        macro_rules! reactions { ($($f:ident),*) => { $( g.$f = num(&stringify!($f)[1..])?; )* } }
        gene_reactions!(reactions);
        let color = get(&ga, "color").unwrap_or("");
        g._color = table
            .iter()
            .find(|(n, _)| *n == color)
            .map(|(_, col)| *col)
            .ok_or("Attribute color does not exist or has not an allowed value.")?;
        genes.push(g);
    }
    if genes.is_empty() {
        return Err("The genetic code has no genes.".into());
    }
    // Only now put the objects on the heap: nothing is left behind by a file that fails.
    c._genes = genes.into_iter().map(JRef::alloc).collect();
    Ok(JRef::alloc(c))
}
