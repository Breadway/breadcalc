//! Numbers. Whole numbers and fractions are exact; everything else is kept to
//! about 120 digits, and may be complex.

use std::cmp::Ordering;

use rug::{Assign, Complex, Float, Integer, Rational, float::Constant, ops::Pow};

/// Bits kept of a number that cannot be exact.
pub const PRECISION: u32 = 400;
/// Bits that may be lost to rounding before a difference counts as real.
const NOISE: i32 = 64;
/// The most bits an exact power may have.
const MOST_BITS: u64 = 1 << 20;

/// Numbers above two to the power of this take too long to write down.
const LARGEST: i32 = 1 << 22;

pub type Res<T> = Result<T, String>;

pub fn fail<T>(why: &str) -> Res<T> {
    Err(why.to_owned())
}

#[derive(Debug, Clone, PartialEq)]
pub enum Num {
    Exact(Rational),
    Near(Complex),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Angle {
    #[default]
    Degrees,
    Radians,
    Gradians,
}

impl From<i64> for Num {
    fn from(n: i64) -> Self {
        Self::Exact(n.into())
    }
}

impl From<Integer> for Num {
    fn from(n: Integer) -> Self {
        Self::Exact(n.into())
    }
}

impl From<Float> for Num {
    fn from(n: Float) -> Self {
        Self::tidy(Complex::with_val(PRECISION, n), None)
    }
}

pub fn pi() -> Float {
    Float::with_val(PRECISION, Constant::Pi)
}

/// The exponent of the larger part, if it is not zero.
fn size(c: &Complex) -> Option<i32> {
    c.real().get_exp().max(c.imag().get_exp())
}

impl Num {
    pub fn ratio(a: i64, b: i64) -> Self {
        Self::Exact((a, b).into())
    }

    pub fn i() -> Self {
        Self::Near(Complex::with_val(PRECISION, (0, 1)))
    }

    /// Drop what is only rounding: compared with `scale`, or with the number
    /// itself.
    fn tidy(mut c: Complex, scale: Option<i32>) -> Self {
        if let Some(scale) = scale.max(size(&c)) {
            let least = scale.saturating_sub(PRECISION as i32 - NOISE);
            let (re, im) = c.as_mut_real_imag();
            for part in [re, im] {
                if part.is_zero() || part.get_exp().is_some_and(|e| e < least) {
                    part.assign(0);
                }
            }
        }
        if c.imag().is_zero()
            && let Some(exact) = simple(c.real())
        {
            return Self::Exact(exact);
        }
        Self::Near(c)
    }

    fn checked(mut c: Complex, scale: Option<i32>) -> Res<Self> {
        let huge = size(&c).is_some_and(|s| s > LARGEST);
        if huge || !c.real().is_finite() || !c.imag().is_finite() {
            return fail("The result is too big, or not defined");
        }
        if size(&c).is_some_and(|s| s < -LARGEST) {
            c.assign(0);
        }
        Ok(Self::tidy(c, scale))
    }

    pub fn complex(&self) -> Complex {
        match self {
            Self::Exact(r) => Complex::with_val(PRECISION, r),
            Self::Near(c) => c.clone(),
        }
    }

    /// For a file. `load` reads it back.
    pub fn save(&self) -> String {
        match self {
            Self::Exact(r) => r.to_string(),
            Self::Near(c) => format!("{} {}", c.real(), c.imag()),
        }
    }

    pub fn load(text: &str) -> Option<Self> {
        let Some((re, im)) = text.split_once(' ') else {
            return Rational::parse(text).ok().map(|r| Self::Exact(r.into()));
        };
        let part = |text| Some(Float::with_val(PRECISION, Float::parse(text).ok()?));
        Self::checked(Complex::with_val(PRECISION, (part(re)?, part(im)?)), None).ok()
    }

    pub fn is_real(&self) -> bool {
        match self {
            Self::Exact(_) => true,
            Self::Near(c) => c.imag().is_zero(),
        }
    }

    pub fn is_zero(&self) -> bool {
        match self {
            Self::Exact(r) => r.is_zero(),
            Self::Near(c) => c.real().is_zero() && c.imag().is_zero(),
        }
    }

    pub fn real(&self) -> Res<Float> {
        match self {
            Self::Exact(r) => Ok(Float::with_val(PRECISION, r)),
            Self::Near(c) if c.imag().is_zero() => Ok(c.real().clone()),
            Self::Near(_) => fail("This only works with real numbers"),
        }
    }

    pub fn whole(&self) -> Res<Integer> {
        match self {
            Self::Exact(r) if r.is_integer() => Ok(r.numer().clone()),
            _ => fail("This only works with whole numbers"),
        }
    }

    pub fn small(&self) -> Res<i64> {
        let whole = self.whole()?;
        whole.to_i64().ok_or_else(|| "That number is too big here".into())
    }

    pub fn order(&self, other: &Self) -> Res<Ordering> {
        if let (Self::Exact(a), Self::Exact(b)) = (self, other) {
            return Ok(a.cmp(b));
        }
        let order = self.real()?.partial_cmp(&other.real()?);
        order.ok_or_else(|| "These cannot be compared".into())
    }

    pub fn sign(&self) -> Res<Ordering> {
        self.order(&0.into())
    }

    pub fn neg(&self) -> Self {
        match self {
            Self::Exact(r) => Self::Exact(Rational::from(-r)),
            Self::Near(c) => Self::tidy(Complex::with_val(PRECISION, -c), None),
        }
    }

    pub fn add(&self, other: &Self) -> Res<Self> {
        if let (Self::Exact(a), Self::Exact(b)) = (self, other) {
            return Ok(Self::Exact(Rational::from(a + b)));
        }
        let (a, b) = (self.complex(), other.complex());
        let scale = size(&a).max(size(&b));
        Self::checked(a + b, scale)
    }

    pub fn sub(&self, other: &Self) -> Res<Self> {
        self.add(&other.neg())
    }

    pub fn mul(&self, other: &Self) -> Res<Self> {
        if let (Self::Exact(a), Self::Exact(b)) = (self, other) {
            return Ok(Self::Exact(Rational::from(a * b)));
        }
        Self::checked(self.complex() * other.complex(), None)
    }

    pub fn div(&self, other: &Self) -> Res<Self> {
        if other.is_zero() {
            return fail("Nothing can be divided by zero");
        }
        if let (Self::Exact(a), Self::Exact(b)) = (self, other) {
            return Ok(Self::Exact(Rational::from(a / b)));
        }
        Self::checked(self.complex() / other.complex(), None)
    }

    pub fn floor(&self) -> Res<Self> {
        Ok(match self {
            Self::Exact(r) => Integer::from(r.floor_ref()).into(),
            _ => self.real()?.floor().into(),
        })
    }

    pub fn ceil(&self) -> Res<Self> {
        Ok(self.neg().floor()?.neg())
    }

    /// Halves go away from zero.
    pub fn round(&self) -> Res<Self> {
        let half = Self::ratio(1, 2);
        match self.sign()? {
            Ordering::Less => self.sub(&half)?.ceil(),
            _ => self.add(&half)?.floor(),
        }
    }

    pub fn trunc(&self) -> Res<Self> {
        match self.sign()? {
            Ordering::Less => self.ceil(),
            _ => self.floor(),
        }
    }

    /// Has the sign of what it is divided by.
    pub fn modulo(&self, by: &Self) -> Res<Self> {
        self.sub(&self.div(by)?.floor()?.mul(by)?)
    }

    pub fn abs(&self) -> Res<Self> {
        match self {
            Self::Exact(r) => Ok(Self::Exact(r.clone().abs())),
            Self::Near(c) => Self::checked(c.clone().abs(), None),
        }
    }

    pub fn part(&self, imaginary: bool) -> Self {
        match self {
            Self::Exact(_) if imaginary => 0.into(),
            Self::Exact(_) => self.clone(),
            Self::Near(c) if imaginary => c.imag().clone().into(),
            Self::Near(c) => c.real().clone().into(),
        }
    }

    pub fn conj(&self) -> Self {
        match self {
            Self::Exact(_) => self.clone(),
            Self::Near(c) => Self::tidy(c.clone().conj(), None),
        }
    }

    pub fn pow(&self, by: &Self) -> Res<Self> {
        if self.is_zero() {
            return match by.part(false).sign()? {
                Ordering::Greater => Ok(0.into()),
                Ordering::Equal => fail("Zero to the power of zero is not defined"),
                Ordering::Less => fail("Nothing can be divided by zero"),
            };
        }
        if let Self::Exact(by) = by {
            if by.is_integer() {
                return self.whole_power(by.numer());
            }
            // An odd root of a negative number is real.
            if self.is_real() && self.sign()? == Ordering::Less && by.denom().is_odd() {
                let size = self.neg().pow(&Self::Exact(by.clone()))?;
                return Ok(if by.numer().is_odd() { size.neg() } else { size });
            }
            if let (Self::Exact(r), Some(degree)) = (self, by.denom().to_u32())
                && let Some(root) = exact_root(&r.clone().abs(), degree)
            {
                if *r > 0 {
                    return Self::Exact(root).whole_power(by.numer());
                }
                if degree == 2 {
                    let root = Self::Exact(root).mul(&Self::i())?;
                    return root.whole_power(by.numer());
                }
            }
        }
        Self::checked(self.complex().pow(by.complex()), None)
    }

    fn whole_power(&self, by: &Integer) -> Res<Self> {
        if let Self::Exact(r) = self {
            let bits = u64::from(r.numer().significant_bits().max(r.denom().significant_bits()));
            if let Some(n) = by.to_i32()
                && bits * u64::from(n.unsigned_abs()) <= MOST_BITS
            {
                return Ok(Self::Exact(r.clone().pow(n)));
            }
            if *r == 1 {
                return Ok(1.into());
            }
        }
        Self::checked(self.complex().pow(by), None)
    }

    pub fn root(&self, degree: &Self) -> Res<Self> {
        self.pow(&Self::from(1).div(degree)?)
    }

    pub fn sqrt(&self) -> Res<Self> {
        self.root(&2.into())
    }

    pub fn exp(&self) -> Res<Self> {
        if self.is_zero() {
            return Ok(1.into());
        }
        Self::checked(self.complex().exp(), None)
    }

    pub fn ln(&self) -> Res<Self> {
        if self.is_zero() {
            return fail("Zero has no logarithm");
        }
        Self::checked(self.complex().ln(), Some(0))
    }

    pub fn log(&self, base: &Self) -> Res<Self> {
        let below = base.ln()?;
        if below.is_zero() {
            return fail("One cannot be the base of a logarithm");
        }
        self.ln()?.div(&below)
    }

    pub fn factorial(&self) -> Res<Self> {
        if let Self::Exact(r) = self
            && r.is_integer()
        {
            if *r < 0 {
                return fail("Negative whole numbers have no factorial");
            }
            if let Some(n) = r.numer().to_u32().filter(|n| *n <= 20_000) {
                return Ok(Integer::from(Integer::factorial(n)).into());
            }
        }
        self.add(&1.into())?.gamma()
    }

    pub fn gamma(&self) -> Res<Self> {
        let x = self.real()?;
        if x.is_integer() && x <= 0 {
            return fail("The gamma function is not defined there");
        }
        let y = if x > 20_000 { x.ln_gamma().exp() } else { x.gamma() };
        Self::checked(y.into(), None)
    }

    /// Run a function of real numbers that has nothing special about it.
    pub fn by(&self, f: impl FnOnce(Float) -> Float) -> Res<Self> {
        Self::checked(Complex::with_val(PRECISION, f(self.real()?)), None)
    }

    /// The same for one that takes complex numbers too.
    pub fn by_complex(&self, f: impl FnOnce(Complex) -> Complex) -> Res<Self> {
        let x = self.complex();
        let scale = size(&x).map(|s| s.min(1));
        Self::checked(f(x), scale)
    }

    /// Complex numbers are always in radians.
    fn radians(&self, angle: Angle) -> Self {
        let half = match angle {
            _ if !self.is_real() => return self.clone(),
            Angle::Radians => return self.clone(),
            Angle::Degrees => 180,
            Angle::Gradians => 200,
        };
        Self::Near(self.complex() * pi() / half)
    }

    fn in_angle(self, angle: Angle) -> Res<Self> {
        let half = match angle {
            _ if !self.is_real() => return Ok(self),
            Angle::Radians => return Ok(self),
            Angle::Degrees => 180,
            Angle::Gradians => 200,
        };
        Self::checked(self.complex() * half / pi(), None)
    }

    /// The part of a full turn, if that is known exactly.
    fn turn(&self, angle: Angle) -> Option<Rational> {
        let Self::Exact(r) = self else { return None };
        let full = match angle {
            Angle::Degrees => 360,
            Angle::Gradians => 400,
            Angle::Radians => return r.is_zero().then(Rational::new),
        };
        let turns = Rational::from(r / full);
        let whole = Integer::from(turns.floor_ref());
        Some(turns - whole)
    }

    pub fn sin(&self, angle: Angle) -> Res<Self> {
        if let Some(exact) = self.turn(angle).and_then(|t| exact_sine(&t)) {
            return Ok(exact);
        }
        let x = self.radians(angle).complex();
        let scale = size(&x);
        Self::checked(x.sin(), scale)
    }

    pub fn cos(&self, angle: Angle) -> Res<Self> {
        let ahead = self.turn(angle).map(|t| {
            let t = t + Rational::from((1, 4));
            if t >= 1 { t - 1u32 } else { t }
        });
        if let Some(exact) = ahead.and_then(|t| exact_sine(&t)) {
            return Ok(exact);
        }
        let x = self.radians(angle).complex();
        let scale = size(&x);
        Self::checked(x.cos(), scale)
    }

    pub fn tan(&self, angle: Angle) -> Res<Self> {
        let below = self.cos(angle)?;
        if below.is_zero() {
            return fail("The tangent is not defined there");
        }
        self.sin(angle)?.div(&below)
    }

    pub fn asin(&self, angle: Angle) -> Res<Self> {
        self.by_complex(Complex::asin)?.in_angle(angle)
    }

    pub fn acos(&self, angle: Angle) -> Res<Self> {
        self.by_complex(Complex::acos)?.in_angle(angle)
    }

    pub fn atan(&self, angle: Angle) -> Res<Self> {
        self.by_complex(Complex::atan)?.in_angle(angle)
    }

    pub fn arg(&self, angle: Angle) -> Res<Self> {
        if self.is_zero() {
            return fail("Zero has no direction");
        }
        let turned = self.complex().arg();
        Self::checked(turned, None)?.in_angle(angle)
    }
}

/// A fraction with a small denominator that `x` only misses by rounding.
fn simple(x: &Float) -> Option<Rational> {
    const PARTS: u32 = 720_720;
    if x.is_zero() {
        return Some(Rational::new());
    }
    if !(-64..=64).contains(&x.get_exp()?) {
        return None;
    }
    let many = Float::with_val(PRECISION, x * PARTS);
    let whole = many.to_integer()?;
    let off = Float::with_val(PRECISION, &many - &whole);
    let least = many.get_exp()? - (PRECISION as i32 - NOISE);
    (off.is_zero() || off.get_exp()? < least).then(|| Rational::from((whole, PARTS)))
}

fn exact_root(r: &Rational, degree: u32) -> Option<Rational> {
    let root = |n: &Integer| {
        let (root, rest) = n.clone().root_rem(Integer::new(), degree);
        rest.is_zero().then_some(root)
    };
    Some((root(r.numer())?, root(r.denom())?).into())
}

fn exact_sine(turn: &Rational) -> Option<Num> {
    let twelfths = Rational::from(turn * 12u32);
    if !twelfths.is_integer() {
        return None;
    }
    Some(match twelfths.numer().to_u32()? {
        0 | 6 => 0.into(),
        1 | 5 => Num::ratio(1, 2),
        3 => 1.into(),
        7 | 11 => Num::ratio(-1, 2),
        9 => (-1).into(),
        _ => return None,
    })
}
