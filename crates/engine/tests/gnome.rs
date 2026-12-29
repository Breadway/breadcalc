//! Compares with the sums that GNOME's calculator is tested with. They are not
//! in this repository: `scripts/gnome-sums.py` reads them from its source.

use breadcalc_engine::{Angle, Session};

/// Where another answer is meant, and why.
const ON_PURPOSE: &[(&str, &str)] = &[
    ("1 inHg in pascal", "GNOME rounds what an inch of mercury is"),
    ("101325 Pascal in inHg", "the same"),
    ("00d", "0 with the prefix for a tenth"),
    ("0b1₁₆", "these are digits in base 16"),
    ("++1", "this can only mean one thing"),
    ("(-10.9)!", "the same number, written with a power of ten"),
    ("func(x;y;z)", "z has a value here"),
    ("diff(x,y)=x-y", "commas work too"),
    (
        "add(add(add(1;1);add(1;1));add(add(1;1);add(1;1)))",
        "GNOME removes add before this",
    ),
];

#[test]
fn agrees_with_gnome() {
    let Some(path) = std::env::var_os("GNOME_SUMS") else {
        return;
    };
    let mut session = Session::default();
    session.values.insert("x".into(), 2.into());
    session.values.insert("y".into(), 3.into());
    let (mut right, mut wrong) = (0, Vec::new());
    for line in std::fs::read_to_string(path).unwrap().lines() {
        let [what, sum, want] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("{line}")
        };
        match what {
            "number_base" => session.style.base = sum.parse().unwrap(),
            "wordlen" => session.word = sum.parse().unwrap_or(64),
            "angle" => {
                session.angle = match sum {
                    "RADIANS" => Angle::Radians,
                    "GRADIANS" => Angle::Gradians,
                    _ => Angle::Degrees,
                }
            }
            "test" => {
                let got = session.enter(sum);
                let same = match &got {
                    // It says 0 when it takes a new function.
                    Ok(got) => got.text == want || (sum.contains(")=") || sum.contains(") =")) && want == "0",
                    Err(_) => want == "ERROR",
                };
                if same || ON_PURPOSE.iter().any(|(s, _)| *s == sum) {
                    right += 1;
                } else {
                    let got = got.map_or_else(|why| format!("error: {why}"), |got| got.text);
                    wrong.push(format!("{sum}  is {got}, not {want}"));
                }
            }
            _ => {}
        }
    }
    println!("{right} right");
    assert!(wrong.is_empty(), "{} wrong\n{}", wrong.len(), wrong.join("\n"));
}
