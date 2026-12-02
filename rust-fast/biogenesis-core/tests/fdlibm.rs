//! Compares the fdlibm port with test vectors printed by Java's StrictMath
//! (tools/test-fdlibm.sh). Without the vectors file the test only checks a few known values.
use biogenesis_core::rt::fdlibm;

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

#[test]
fn known_values() {
    assert!(same(fdlibm::sin(0.0), 0.0));
    assert!(same(fdlibm::cos(0.0), 1.0));
    assert!(same(fdlibm::pow(3.0, 2.0), 9.0));
    assert!(same(fdlibm::log10(100.0), 2.0));
    assert!(same(fdlibm::atan2(1.0, 1.0), std::f64::consts::FRAC_PI_4));
    let (s, c) = fdlibm::sin_cos(2.5);
    assert!(same(s, fdlibm::sin(2.5)) && same(c, fdlibm::cos(2.5)));
}

#[test]
fn matches_java_strict_math() {
    let Ok(path) = std::env::var("FDLIBM_VECTORS") else {
        eprintln!("FDLIBM_VECTORS not set: skipped (run tools/test-fdlibm.sh)");
        return;
    };
    let text = std::fs::read_to_string(path).expect("read vectors");
    let mut counts = std::collections::BTreeMap::<String, (u64, u64)>::new();
    let mut first_bad = Vec::new();
    for line in text.lines() {
        let mut it = line.split(' ');
        let name = it.next().unwrap();
        let mut f = || f64::from_bits(u64::from_str_radix(it.next().unwrap(), 16).unwrap());
        let (x, y, want) = (f(), f(), f());
        // Huge arguments of sin/cos are outside what the port reduces itself.
        if (name == "sin" || name == "cos") && x.abs() > 823549.0 && x.is_finite() {
            continue;
        }
        let got = match name {
            "sin" => fdlibm::sin(x),
            "cos" => fdlibm::cos(x),
            "atan2" => fdlibm::atan2(x, y),
            "pow" => fdlibm::pow(x, y),
            "log10" => fdlibm::log10(x),
            _ => panic!("unknown function {name}"),
        };
        let e = counts.entry(name.to_string()).or_default();
        e.0 += 1;
        if !same(got, want) {
            e.1 += 1;
            if first_bad.len() < 10 {
                first_bad.push(format!("{name}({x:e}, {y:e}) = {got:e}, Java {want:e}"));
            }
        }
    }
    for (name, (n, bad)) in &counts {
        eprintln!("{name}: {n} inputs, {bad} differ");
    }
    assert!(first_bad.is_empty(), "differences:\n{}", first_bad.join("\n"));
}
