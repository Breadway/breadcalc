use breadcalc_engine::{Angle, Form, Num, Session, bits, factors, fraction, set_rates};

fn sum(text: &str) -> String {
    match Session::default().preview(text) {
        Ok(answer) if answer.unit.is_empty() => answer.text,
        Ok(answer) => format!("{} {}", answer.text, answer.unit),
        Err(why) => format!("error: {why}"),
    }
}

fn all(sums: &[(&str, &str)]) {
    let wrong: Vec<_> = sums.iter().filter(|(text, want)| sum(text) != *want).collect();
    let said: Vec<_> = wrong
        .iter()
        .map(|(text, want)| format!("{text} is {}, not {want}", sum(text)))
        .collect();
    assert!(wrong.is_empty(), "{}", said.join("\n"));
}

#[test]
fn decimals_are_exact() {
    all(&[
        ("0.1 + 0.2", "0.3"),
        ("1/3*3", "1"),
        ("1/3 + 1/6 - 1/2", "0"),
        ("√2^2", "2"),
        ("sqrt(2)*sqrt(8)", "4"),
        ("1e30 + 1 - 1e30", "1"),
        ("sin(60)^2", "0.75"),
        ("10^100/10^98", "100"),
        ("√(1/4)", "0.5"),
    ]);
}

#[test]
fn everyday_ways_of_writing() {
    all(&[
        ("1,234,567 + 1", "1234568"),
        ("max(1,5,3)", "5"),
        ("max(1;5;3)", "5"),
        ("2(3+4", "14"),
        ("sin 2π", "0.109442607"),
        ("log2(8)", "3"),
        ("log(8; 2)", "3"),
        ("50 + 20%", "60"),
        ("20% of 80", "16"),
        ("12 times 12", "144"),
        ("2 Plus 3 times 4", "14"),
        ("(9 minus 2) multiplied by 3", "21"),
        ("100 divided by 8", "12.5"),
        ("5! minus 20", "100"),
        ("3 times", "error: Something is missing at the end"),
        ("times 3", "error: times is not known"),
        ("4k7", "4700"),
        ("3 + ", "error: Something is missing at the end"),
        ("2 3", "error: A sign is missing, or is in the wrong place"),
        ("nope(3)", "error: There is no function called nope"),
        ("10 / 0", "error: Nothing can be divided by zero"),
    ]);
}

#[test]
fn units() {
    all(&[
        ("5 ft 3 in to cm", "160.02 cm"),
        ("100 km/h to mph", "62.137119224 mph"),
        ("100 km÷h to mph", "62.137119224 mph"),
        ("20 °C to °F", "68 °F"),
        ("-40 C to F", "−40 °F"),
        ("8 L/100km to mpg", "29.401822917 mpg"),
        ("2 pints to ml", "946.352946 mL"),
        ("12 pt to in", "0.166666667 in"),
        ("90 minutes in hours", "1.5 h"),
        ("2*3 kg to lb", "13.227735731 lb"),
        ("1 Gbps to MB/s", "125 MB/s"),
        ("3 kg to m", "error: Kilograms cannot become metres"),
    ]);
}

#[test]
fn more_functions() {
    all(&[
        ("isprime(97)", "1"),
        ("nextprime(100)", "101"),
        ("modinv(3; 11)", "4"),
        ("modexp(2; 100; 7)", "2"),
        ("fib 100", "354224848179261915075"),
        ("median(3;1;2;4)", "2.5"),
        ("stdev(2;4;4;4;5;5;7;9)^2*7", "32"),
        ("round(2.345; 2)", "2.35"),
        ("atan2(1; -1)", "135"),
        ("erf 0", "0"),
        ("zeta(2) - pi^2/6", "0"),
        ("gamma 5", "24"),
        ("popcount 255", "8"),
        ("bswap 1", "72057594037927936"),
        (
            "rol(1; 63) = 1",
            "error: Write a new function like area(w; h) = w × h",
        ),
        ("pmt(100000; 0.01; 12)", "8884.878867834"),
        ("ddb(8000; 6; 4)", "790.12345679"),
        ("syd(8000; 900; 6; 5)", "676.19047619"),
        ("sln(8000; 900; 6)", "1183.333333333"),
        ("ctrm(0.0075; 20000; 8000)", "122.629672405"),
    ]);
}

#[test]
fn names_and_functions_are_kept() {
    let mut session = Session::default();
    assert_eq!(session.enter("rate2 = 5%").unwrap().text, "0.05");
    session.enter("tax(x) = x × (1 + rate2) @ With tax").unwrap();
    assert_eq!(session.enter("tax(200)").unwrap().text, "210");
    assert_eq!(session.enter("ans / 2").unwrap().text, "105");
    assert!(session.enter("sin = 3").is_err());
    assert!(session.enter("loop(x) = loop(x) + 1").is_err());
    assert!(session.enter("bad(x) = x + nothing").is_err());
}

#[test]
fn bases_and_forms() {
    let mut session = Session::default();
    session.style.base = 16;
    assert_eq!(session.preview("FF + 1").unwrap().text, "100");
    session.style.base = 10;
    session.style.groups = true;
    assert_eq!(session.preview("1234567.5").unwrap().text, "1,234,567.5");
    session.style.form = Form::Engineering;
    assert_eq!(session.preview("1234567").unwrap().text, "1.234567×10⁶");
    session.style.form = Form::Scientific;
    session.style.places = 2;
    assert_eq!(session.preview("9.999").unwrap().text, "1×10¹");
    session.angle = Angle::Radians;
    assert_eq!(session.preview("cos π").unwrap().text, "−1");
    assert_eq!(bits(&(-1).into(), 8).unwrap(), 255);
}

#[test]
fn nothing_hangs_or_crashes() {
    let brackets = "(".repeat(5000);
    let nines = "9^".repeat(3000) + "9";
    let many = "9".repeat(19_000);
    for text in [
        &brackets,
        &nines,
        &many,
        "9^9^9^9",
        "2^2^2^2^2^2",
        "((((",
        "1e99999!",
        "10^-999999",
        "|||",
        "=",
        "@",
        "√",
        "0x",
        "₂",
        "1<<99999",
        "lngamma(1e9999)",
        "e^e^e^9",
        "sin(1e999)",
        "((9!)!)!",
        "zeta(1e300)",
        "gamma(-1e80+0.5)",
    ] {
        let start = std::time::Instant::now();
        let _ = Session::default().preview(text);
        assert!(start.elapsed().as_secs() < 4, "{}", &text[..text.len().min(20)]);
    }
}

#[test]
fn numbers_survive_a_file() {
    for text in ["1/3", "π", "2i", "-5", "sqrt(-3)+2", "1e-30"] {
        let value = Session::default().preview(text).unwrap().value;
        let back = Num::load(&value.save()).unwrap();
        assert!(back.sub(&value).unwrap().is_zero() || back == value, "{text}");
    }
    assert!(Num::load("x").is_none());
}

#[test]
fn fractions_factors_and_money() {
    let value = Session::default().preview("7/4").unwrap().value;
    assert_eq!(fraction(&value).unwrap(), "7/4 = 1 3/4");
    assert_eq!(
        factors(&360.into()).unwrap(),
        [(2.into(), 3), (3.into(), 2), (5.into(), 1)]
    );
    set_rates(
        [
            ("EUR", "Euro", "1"),
            ("USD", "US dollar", "1.25"),
            ("XXX", "Bad", "1.2.3"),
        ]
        .into_iter(),
    );
    assert_eq!(sum("10 USD to EUR"), "8 EUR");
    assert_eq!(sum("10€ in $"), "12.5 USD");
    assert_eq!(
        sum("1 XXX to EUR"),
        "error: Say what unit it is in, such as 5 EUR to EUR"
    );
}
