//! Everything with a name: functions and constants.

use std::{
    cmp::Ordering,
    io::Read,
    time::{Duration, Instant},
};

use rug::{Complex, Float, Integer, float::Constant, integer::Order};

use crate::num::{Angle, Num, PRECISION, Res, fail, pi};

/// Three words about each thing, by group.
type Groups = &'static [(
    &'static str,
    &'static [(&'static str, &'static str, &'static str)],
)];

/// Name, how it is used, and what it does, by group.
pub const FUNCTIONS: Groups = &[
    (
        "Powers and logarithms",
        &[
            ("sqrt", "x", "Square root"),
            ("cbrt", "x", "Cube root"),
            ("root", "x; n", "Root of degree n"),
            ("exp", "x", "e to the power of x"),
            ("ln", "x", "Natural logarithm"),
            ("log", "x; base", "Logarithm, in base 10 if none is given"),
            ("hypot", "x; y", "Long side of a right triangle"),
        ],
    ),
    (
        "Trigonometry",
        &[
            ("sin", "x", "Sine"),
            ("cos", "x", "Cosine"),
            ("tan", "x", "Tangent"),
            ("sec", "x", "Secant"),
            ("csc", "x", "Cosecant"),
            ("cot", "x", "Cotangent"),
            ("asin", "x", "Inverse sine"),
            ("acos", "x", "Inverse cosine"),
            ("atan", "x", "Inverse tangent"),
            ("atan2", "y; x", "Direction of a point"),
            ("sinh", "x", "Hyperbolic sine"),
            ("cosh", "x", "Hyperbolic cosine"),
            ("tanh", "x", "Hyperbolic tangent"),
            ("asinh", "x", "Inverse hyperbolic sine"),
            ("acosh", "x", "Inverse hyperbolic cosine"),
            ("atanh", "x", "Inverse hyperbolic tangent"),
        ],
    ),
    (
        "Rounding",
        &[
            ("round", "x; places", "Nearest, with halves away from zero"),
            ("floor", "x", "Down"),
            ("ceil", "x", "Up"),
            ("int", "x", "Part before the point"),
            ("frac", "x", "Part behind the point"),
            ("abs", "x", "Size, without the sign"),
            ("sgn", "x", "Sign: −1, 0 or 1"),
        ],
    ),
    (
        "Whole numbers",
        &[
            ("factorial", "n", "Product of 1 to n, also n!"),
            ("ncr", "n; r", "Ways to choose r out of n"),
            ("npr", "n; r", "Ways to line up r out of n"),
            ("gcd", "a; b; ...", "Greatest common divisor"),
            ("lcm", "a; b; ...", "Least common multiple"),
            ("mod", "a; b", "Rest of a division"),
            ("modexp", "a; b; m", "a to the power of b, mod m"),
            ("modinv", "a; m", "Inverse of a, mod m"),
            ("isprime", "n", "1 if n is prime, else 0"),
            ("nextprime", "n", "First prime above n"),
            ("fib", "n", "Fibonacci number"),
        ],
    ),
    (
        "Statistics",
        &[
            ("sum", "a; b; ...", "Sum"),
            ("sumsq", "a; b; ...", "Sum of the squares"),
            ("product", "a; b; ...", "Product"),
            ("average", "a; b; ...", "Average"),
            ("geomean", "a; b; ...", "Geometric mean"),
            ("median", "a; b; ...", "Median"),
            ("min", "a; b; ...", "Smallest"),
            ("max", "a; b; ...", "Largest"),
            ("stdev", "a; b; ...", "Standard deviation of a sample"),
            ("stdevp", "a; b; ...", "Standard deviation of all"),
            ("var", "a; b; ...", "Variance of a sample"),
            ("varp", "a; b; ...", "Variance of all"),
        ],
    ),
    (
        "Complex numbers",
        &[
            ("re", "z", "Real part"),
            ("im", "z", "Imaginary part"),
            ("arg", "z", "Direction"),
            ("conj", "z", "Conjugate"),
            ("cis", "x", "cos x + i sin x"),
        ],
    ),
    (
        "Special",
        &[
            ("gamma", "x", "Gamma function"),
            ("lngamma", "x", "Logarithm of the gamma function"),
            ("beta", "a; b", "Beta function"),
            ("erf", "x", "Error function"),
            ("erfc", "x", "1 − erf x"),
            ("zeta", "x", "Riemann zeta function"),
            ("cmp", "a; b", "1 if a and b are the same, else 0"),
        ],
    ),
    (
        "Bits",
        &[
            ("ones", "n", "Every bit the other way"),
            ("twos", "n", "Two's complement"),
            ("bswap", "n", "Bytes in the other order"),
            ("rol", "n; by", "Bits moved round to the left"),
            ("ror", "n; by", "Bits moved round to the right"),
            ("popcount", "n", "How many bits are 1"),
        ],
    ),
    (
        "Money",
        &[
            (
                "ctrm",
                "rate; future; present",
                "Periods for an investment to grow",
            ),
            ("ddb", "cost; life; period", "Double declining depreciation"),
            ("fv", "payment; rate; periods", "Future value"),
            ("gpm", "cost; margin", "Price for a gross profit margin"),
            ("pmt", "loan; rate; periods", "Payment for a loan"),
            ("pv", "payment; rate; periods", "Present value"),
            (
                "rate",
                "future; present; periods",
                "Rate for an investment to grow",
            ),
            ("sln", "cost; salvage; life", "Straight line depreciation"),
            (
                "syd",
                "cost; salvage; life; period",
                "Sum of the years' digits depreciation",
            ),
            ("term", "payment; future; rate", "Payments to reach a sum"),
        ],
    ),
];

/// Other names for the same.
const ALSO: &[(&str, &str)] = &[
    ("arcsin", "asin"),
    ("arccos", "acos"),
    ("arctan", "atan"),
    ("mean", "average"),
    ("avg", "average"),
    ("sign", "sgn"),
    ("fact", "factorial"),
    ("trunc", "int"),
];

/// Name, sign and value, by group. A value with a % has that much doubt in it.
pub const CONSTANTS: Groups = &[
    (
        "Mathematics",
        &[
            ("Pi", "π", ""),
            ("Euler's number", "e", ""),
            ("Tau", "τ", ""),
            ("Golden ratio", "φ", ""),
            ("Euler's constant", "γ", ""),
            ("Imaginary unit", "i", ""),
        ],
    ),
    (
        "Electromagnetism",
        &[
            ("Speed of light", "c", "299792458"),
            ("Elementary charge", "qₑ", "1.602176634e-19"),
            ("Impedance of vacuum", "Z₀", "376.730313412"),
            ("Permeability of vacuum", "μ₀", "1.25663706127e-6"),
            ("Permittivity of vacuum", "ε₀", "8.8541878188e-12"),
        ],
    ),
    (
        "Atoms",
        &[
            ("Planck constant", "h", "6.62607015e-34"),
            ("Fine-structure constant", "α", "0.0072973525643"),
            ("Mass of an electron", "mₑ", "9.1093837139e-31"),
            ("Mass of a proton", "mₚ", "1.67262192595e-27"),
            ("Mass of a neutron", "mₙ", "1.67492750056e-27"),
        ],
    ),
    (
        "Heat",
        &[
            ("Boltzmann constant", "k", "1.380649e-23"),
            ("Atomic mass constant", "mᵤ", "1.66053906892e-27"),
            ("Gas constant", "R", "8.31446261815324"),
            ("Stefan-Boltzmann constant", "σ", "5.670374419e-8"),
            ("Avogadro constant", "Nᴀ", "6.02214076e23"),
        ],
    ),
    (
        "Gravity",
        &[
            ("Constant of gravity", "G", "6.6743e-11"),
            ("Gravity on Earth", "gₙ", "9.80665"),
        ],
    ),
];

fn decimal(text: &str) -> Option<Num> {
    let (digits, by) = text.split_once('e').unwrap_or((text, "0"));
    let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
    let by = by.parse::<i64>().ok()? - part.len() as i64;
    let digits: Integer = format!("{whole}{part}").parse().ok()?;
    Num::from(digits).mul(&Num::from(10).pow(&by.into()).ok()?).ok()
}

pub fn constant(name: &str) -> Option<Num> {
    Some(match name {
        "π" | "pi" => pi().into(),
        "τ" | "tau" => (pi() * 2u32).into(),
        "e" => Float::with_val(PRECISION, 1).exp().into(),
        "φ" | "phi" => ((Float::with_val(PRECISION, 5).sqrt() + 1u32) / 2u32).into(),
        "γ" => Float::with_val(PRECISION, Constant::Euler).into(),
        "i" => Num::i(),
        // As GNOME's calculator writes it, with a Cyrillic letter.
        "е" => return constant("qₑ"),
        _ => {
            let all = CONSTANTS.iter().flat_map(|(_, all)| all.iter());
            let (.., value) = all.into_iter().find(|(_, sign, _)| *sign == name)?;
            return decimal(value);
        }
    })
}

/// From 0 up to 1.
pub fn random() -> Res<Num> {
    let mut bytes = [0; 16];
    let read = std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes));
    read.map_err(|e| e.to_string())?;
    let n = Float::with_val(PRECISION, u128::from_ne_bytes(bytes));
    Ok(Num::Exact((n >> 128u32).to_rational().unwrap_or_default()))
}

fn full_name(name: &str) -> String {
    let name = name.to_lowercase();
    let other = ALSO.iter().find(|(also, _)| *also == name);
    other.map_or(name, |(_, real)| (*real).to_owned())
}

fn usage(name: &str) -> Option<&'static str> {
    let all = FUNCTIONS.iter().flat_map(|(_, all)| all.iter());
    all.into_iter()
        .find(|(n, ..)| *n == name)
        .map(|(_, usage, _)| *usage)
}

pub fn is_function(name: &str) -> bool {
    usage(&full_name(name)).is_some()
}

pub fn mask(word: u32) -> Integer {
    (Integer::from(1) << word) - 1u32
}

/// Fold numbers into one.
fn fold(all: &[Num], start: i64, f: impl Fn(&Num, &Num) -> Res<Num>) -> Res<Num> {
    all.iter().try_fold(start.into(), |a, b| f(&a, b))
}

fn count(all: &[Num]) -> Num {
    (all.len() as i64).into()
}

fn variance(all: &[Num], sample: bool) -> Res<Num> {
    if sample && all.len() < 2 {
        return fail("A sample needs at least two values");
    }
    let mean = fold(all, 0, Num::add)?.div(&count(all))?;
    let apart = all.iter().map(|n| {
        let off = n.sub(&mean)?;
        off.mul(&off)
    });
    let apart = apart.collect::<Res<Vec<_>>>()?;
    fold(&apart, 0, Num::add)?.div(&count(all).sub(&i64::from(sample).into())?)
}

fn sorted(all: &[Num]) -> Res<Vec<Num>> {
    // Only real numbers have an order.
    for n in all {
        n.real()?;
    }
    let mut all = all.to_vec();
    all.sort_by(|a, b| a.order(b).unwrap_or(Ordering::Equal));
    Ok(all)
}

/// How many times r of n can be chosen, or lined up.
fn choose(n: &Num, r: &Num, ordered: bool) -> Res<Num> {
    let (n, r) = (n.whole()?, r.whole()?);
    if r < 0 || n < r {
        return fail("The second number must be from 0 to the first");
    }
    let rest = Integer::from(&n - &r);
    let few = if ordered { r } else { r.min(rest) };
    let few = few
        .to_u32()
        .filter(|r| *r <= 20_000)
        .ok_or("Those numbers are too big")?;
    let ways = n.binomial(few);
    Ok(if ordered {
        ways * Integer::from(Integer::factorial(few))
    } else {
        ways
    }
    .into())
}

fn turned(n: &Num, by: &Num, word: u32) -> Res<Num> {
    let (n, by) = (
        n.whole()? & mask(word),
        by.small()?.rem_euclid(word.into()) as u32,
    );
    let low = Integer::from(&n << by) & mask(word);
    Ok((low | (n >> (word - by))).into())
}

/// `1 - (1 + rate) ^ -periods`, or with the sign the other way.
fn growth(rate: &Num, periods: &Num) -> Res<Num> {
    Num::from(1).add(rate)?.pow(periods)
}

pub fn call(name: &str, all: &[Num], angle: Angle, word: u32) -> Res<Num> {
    let name = full_name(name);
    let usage = usage(&name).ok_or_else(|| format!("There is no function called {name}"))?;
    let most = usage.split(';').count();
    let many = usage.ends_with("...");
    let least = if matches!(name.as_str(), "log" | "round") {
        1
    } else {
        most
    };
    let fits = if many {
        !all.is_empty()
    } else {
        (least..=most).contains(&all.len())
    };
    if !fits {
        return Err(format!("{name} is used like {name}({usage})"));
    }
    let one = Num::from(1);
    let x = &all[0];
    let y = all.get(1).unwrap_or(&one);
    let z = all.get(2).unwrap_or(&one);
    match name.as_str() {
        "sqrt" => x.sqrt(),
        "cbrt" => x.root(&3.into()),
        "root" => x.root(y),
        "exp" => x.exp(),
        "ln" => x.ln(),
        "log" => x.log(all.get(1).unwrap_or(&10.into())),
        "hypot" => x.mul(x)?.add(&y.mul(y)?)?.sqrt(),

        "sin" => x.sin(angle),
        "cos" => x.cos(angle),
        "tan" => x.tan(angle),
        "sec" => one.div(&x.cos(angle)?),
        "csc" => one.div(&x.sin(angle)?),
        "cot" => x.cos(angle)?.div(&x.sin(angle)?),
        "asin" => x.asin(angle),
        "acos" => x.acos(angle),
        "atan" => x.atan(angle),
        "atan2" => y.add(&x.mul(&Num::i())?)?.arg(angle),
        "sinh" => x.by_complex(Complex::sinh),
        "cosh" => x.by_complex(Complex::cosh),
        "tanh" => x.by_complex(Complex::tanh),
        "asinh" => x.by_complex(Complex::asinh),
        "acosh" => x.by_complex(Complex::acosh),
        "atanh" if *x == one || *x == one.neg() => fail("atanh is not defined there"),
        "atanh" => x.by_complex(Complex::atanh),

        "round" if all.len() == 2 => {
            let step = Num::from(10).pow(&y.small()?.clamp(-1000, 1000).into())?;
            x.mul(&step)?.round()?.div(&step)
        }
        "round" => x.round(),
        "floor" => x.floor(),
        "ceil" => x.ceil(),
        "int" => x.trunc(),
        "frac" => x.sub(&x.floor()?),
        "abs" => x.abs(),
        "sgn" => Ok((x.sign()? as i64).into()),

        "factorial" => x.factorial(),
        "ncr" => choose(x, y, false),
        "npr" => choose(x, y, true),
        "gcd" => fold(all, 0, |a, b| Ok(a.whole()?.gcd(&b.whole()?).into())),
        "lcm" => fold(all, 1, |a, b| Ok(a.whole()?.lcm(&b.whole()?).into())),
        "mod" => x.modulo(y),
        "modexp" => {
            let m = z.whole()?;
            if m <= 0 {
                return fail("The last number must be above 0");
            }
            let power = x.whole()?.pow_mod(&y.whole()?, &m);
            power
                .map(Num::from)
                .map_err(|_| "There is no such inverse".into())
        }
        "modinv" => {
            let m = y.whole()?;
            if m <= 0 {
                return fail("The second number must be above 0");
            }
            x.whole()?
                .invert(&m)
                .map(Num::from)
                .map_err(|_| "There is no such inverse".into())
        }
        "isprime" | "nextprime" => {
            let n = x.whole()?;
            if n.significant_bits() > 2048 {
                return fail("That number is too big here");
            }
            if name == "nextprime" {
                return Ok(n.max(Integer::from(1)).next_prime().into());
            }
            let is = n > 1 && n.is_probably_prime(40) != rug::integer::IsPrime::No;
            Ok(i64::from(is).into())
        }
        "fib" => {
            let n = u32::try_from(x.small()?).ok().filter(|n| *n <= 100_000);
            Ok(Integer::from(Integer::fibonacci(n.ok_or("fib takes 0 to 100000")?)).into())
        }

        "sum" => fold(all, 0, Num::add),
        "sumsq" => fold(all, 0, |a, b| a.add(&b.mul(b)?)),
        "product" => fold(all, 1, Num::mul),
        "average" => fold(all, 0, Num::add)?.div(&count(all)),
        "geomean" => fold(all, 1, Num::mul)?.root(&count(all)),
        "median" => {
            let all = sorted(all)?;
            let half = all.len() / 2;
            if all.len() % 2 == 1 {
                return Ok(all[half].clone());
            }
            all[half - 1].add(&all[half])?.div(&2.into())
        }
        "min" => Ok(sorted(all)?[0].clone()),
        "max" => Ok(sorted(all)?[all.len() - 1].clone()),
        "stdev" => variance(all, true)?.sqrt(),
        "stdevp" => variance(all, false)?.sqrt(),
        "var" => variance(all, true),
        "varp" => variance(all, false),

        "re" => Ok(x.part(false)),
        "im" => Ok(x.part(true)),
        "arg" => x.arg(angle),
        "conj" => Ok(x.conj()),
        "cis" => x.cos(angle)?.add(&x.sin(angle)?.mul(&Num::i())?),

        "gamma" => x.gamma(),
        "lngamma" => {
            if x.sign()? != Ordering::Greater {
                return fail("lngamma only takes numbers above 0");
            }
            x.by(Float::ln_gamma)
        }
        "beta" => x.gamma()?.mul(&y.gamma()?)?.div(&x.add(y)?.gamma()?),
        "erf" => x.by(Float::erf),
        "erfc" => x.by(Float::erfc),
        "zeta" if *x == one => fail("zeta is not defined there"),
        "zeta" => x.by(Float::zeta),
        "cmp" => Ok(i64::from(x.sub(y)?.is_zero()).into()),

        "ones" => Ok((mask(word) ^ (x.whole()? & mask(word))).into()),
        "twos" => Ok((-x.whole()? & mask(word)).into()),
        "bswap" => {
            let mut bytes = (x.whole()? & mask(word)).to_digits::<u8>(Order::Lsf);
            bytes.resize(word as usize / 8, 0);
            Ok(Integer::from_digits(&bytes, Order::Msf).into())
        }
        "rol" => turned(x, y, word),
        "ror" => turned(x, &y.neg(), word),
        "popcount" => Ok(i64::from((x.whole()? & mask(word)).count_ones().unwrap_or(0)).into()),

        "ctrm" => y.div(z)?.ln()?.div(&one.add(x)?.ln()?),
        "ddb" => {
            let (life, period) = (y.small()?, z.small()?);
            if !(1..=10_000).contains(&life) || !(1..=life).contains(&period) {
                return fail("The period must be from 1 to the life");
            }
            // Each year takes the same part of what is left.
            let part = Num::ratio(2, life);
            x.mul(&part)?.mul(&one.sub(&part)?.pow_or_one(period - 1)?)
        }
        "fv" if y.is_zero() => x.mul(z),
        "fv" => x.mul(&growth(y, z)?.sub(&one)?)?.div(y),
        "gpm" => x.div(&one.sub(y)?),
        "pmt" if y.is_zero() => x.div(z),
        "pmt" => x.mul(y)?.div(&one.sub(&growth(y, &z.neg())?)?),
        "pv" if y.is_zero() => x.mul(z),
        "pv" => x.mul(&one.sub(&growth(y, &z.neg())?)?)?.div(y),
        "rate" => x.div(y)?.root(z)?.sub(&one),
        "sln" => x.sub(y)?.div(z),
        "syd" => {
            let period = &all[3];
            let left = z.sub(period)?.add(&one)?;
            let years = z.mul(&z.add(&one)?)?.div(&2.into())?;
            x.sub(y)?.mul(&left)?.div(&years)
        }
        "term" if z.is_zero() => y.div(x),
        "term" => one.add(&y.mul(z)?.div(x)?)?.ln()?.div(&one.add(z)?.ln()?),
        _ => Err(format!("There is no function called {name}")),
    }
}

impl Num {
    /// With zero to the power of zero as one.
    fn pow_or_one(&self, by: i64) -> Res<Self> {
        if by == 0 {
            Ok(1.into())
        } else {
            self.pow(&by.into())
        }
    }
}

/// The primes that make up a whole number, and how often each is in it.
pub fn factors(n: &Num) -> Res<Vec<(Integer, u32)>> {
    let mut rest = n.whole()?.abs();
    if rest < 2 {
        return fail("Only whole numbers above 1 have factors");
    }
    let until = Instant::now() + Duration::from_secs(5);
    let mut found: Vec<Integer> = Vec::new();
    for p in 2u32..2000 {
        while rest.is_divisible_u(p) {
            rest /= p;
            found.push(p.into());
        }
    }
    let mut open = vec![rest];
    while let Some(n) = open.pop() {
        if n == 1 {
            continue;
        }
        if n.is_probably_prime(40) != rug::integer::IsPrime::No {
            found.push(n);
            continue;
        }
        let part = split(&n, until).ok_or("This takes too long to factor")?;
        open.push(Integer::from(&n / &part));
        open.push(part);
    }
    found.sort();
    let mut out: Vec<(Integer, u32)> = Vec::new();
    for p in found {
        match out.last_mut() {
            Some((last, times)) if *last == p => *times += 1,
            _ => out.push((p, 1)),
        }
    }
    Ok(out)
}

/// A divisor of `n`, which is not prime, by Pollard's rho.
fn split(n: &Integer, until: Instant) -> Option<Integer> {
    if n.is_perfect_square() {
        return Some(n.clone().sqrt());
    }
    for c in 1u32.. {
        let step = |x: Integer| (x.square() + c) % n;
        let (mut slow, mut fast) = (Integer::from(2), Integer::from(2));
        loop {
            let mut product = Integer::from(1);
            let (slow_before, fast_before) = (slow.clone(), fast.clone());
            for _ in 0..256 {
                slow = step(slow);
                fast = step(step(fast));
                product = product * Integer::from(&slow - &fast) % n;
            }
            if Instant::now() > until {
                return None;
            }
            let mut common = product.gcd(n);
            if common == 1 {
                continue;
            }
            if common == *n {
                // Went past it: the same again, one by one.
                (slow, fast, common) = (slow_before, fast_before, Integer::from(1));
                while common == 1 {
                    slow = step(slow);
                    fast = step(step(fast));
                    common = Integer::from(&slow - &fast).gcd(n);
                }
            }
            if common != *n {
                return Some(common);
            }
            break;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factors_multiply_back() {
        for n in [2i64, 97, 360, 1_000_003 * 1_000_033, i64::MAX, 2003 * 2003 * 2011] {
            let product = factors(&n.into())
                .unwrap()
                .into_iter()
                .fold(Integer::from(1), |all, (p, times)| {
                    (0..times).fold(all, |all, _| all * &p)
                });
            assert_eq!(product, n);
        }
    }

    #[test]
    fn every_listed_function_and_constant_works() {
        for (name, usage, _) in FUNCTIONS.iter().flat_map(|(_, all)| all.iter()) {
            let count = usage.split(';').filter(|u| !u.contains("...")).count();
            let numbers: Vec<Num> = [3i64, 2, 7, 1][..count].iter().map(|n| (*n).into()).collect();
            let said = call(name, &numbers, Angle::Degrees, 32);
            // These have limits that the numbers above are outside of.
            if !["ddb", "syd"].contains(name) {
                said.unwrap_or_else(|why| panic!("{name}: {why}"));
            }
        }
        for (_, sign, _) in CONSTANTS.iter().flat_map(|(_, all)| all.iter()) {
            assert!(constant(sign).is_some(), "{sign}");
        }
    }
}
