//! Writes numbers down.

use std::cmp::Ordering;

use rug::{Complete, Integer, Rational, ops::Pow};

use crate::num::Num;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Form {
    /// Plain, unless that would be very long.
    #[default]
    Auto,
    Fixed,
    Scientific,
    /// The power of ten goes in steps of three.
    Engineering,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    pub form: Form,
    /// The most digits behind the point.
    pub places: u32,
    pub zeroes: bool,
    pub groups: bool,
    pub base: u32,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            form: Form::Auto,
            places: 9,
            zeroes: false,
            groups: false,
            base: 10,
        }
    }
}

/// Plain numbers get no longer than this, or than the second if they are whole.
const LONGEST: i64 = 32;
const LONGEST_WHOLE: i64 = 100;

pub fn small(n: i64, row: &str) -> String {
    let row: Vec<char> = row.chars().collect();
    let sign = if n < 0 { "⁻" } else { "" };
    let digits = n.unsigned_abs().to_string();
    let digits = digits.bytes().map(|d| row[usize::from(d - b'0')]);
    sign.chars().chain(digits).collect()
}

pub fn above(n: i64) -> String {
    small(n, "⁰¹²³⁴⁵⁶⁷⁸⁹")
}

fn power(base: u32, by: i64) -> Rational {
    Rational::from(base).pow(by as i32)
}

fn rounded(r: &Rational) -> Integer {
    let twice: Rational = (r * 2u32).complete() + 1u32;
    (twice / 2u32).floor().into_numer_denom().0
}

fn grouped(digits: &str, by: usize) -> String {
    let mut out = String::new();
    for (n, c) in digits.chars().enumerate() {
        if n > 0 && (digits.len() - n).is_multiple_of(by) {
            out.push(if by == 3 { ',' } else { ' ' });
        }
        out.push(c);
    }
    out
}

/// A size, without its sign.
fn plain(size: &Rational, style: &Style) -> String {
    let scaled = rounded(&(size * power(style.base, style.places.into())));
    let mut digits = scaled.to_string_radix(style.base as i32).to_uppercase();
    let places = style.places as usize;
    if digits.len() <= places {
        digits.insert_str(0, &"0".repeat(places + 1 - digits.len()));
    }
    let (whole, part) = digits.split_at(digits.len() - places);
    let part = if style.zeroes {
        part
    } else {
        part.trim_end_matches('0')
    };
    let whole = if style.groups {
        grouped(whole, if style.base == 10 { 3 } else { 4 })
    } else {
        whole.to_owned()
    };
    if part.is_empty() {
        whole
    } else {
        format!("{whole}.{part}")
    }
}

fn scientific(size: &Rational, style: &Style, step: i64) -> String {
    let base = f64::from(style.base);
    let bits = i64::from(size.numer().significant_bits()) - i64::from(size.denom().significant_bits());
    let mut by = (bits as f64 / base.log2()).floor() as i64;
    while *size >= power(style.base, by + 1) {
        by += 1;
    }
    while *size < power(style.base, by) {
        by -= 1;
    }
    // Rounding may add a digit: 9.99 becomes 10.
    let near = |by: i64| size / power(style.base, by);
    let places = power(style.base, style.places.into());
    if rounded(&(near(by) * &places)) >= (&places * style.base).complete() {
        by += 1;
    }
    by = by.div_euclid(step) * step;
    let front = plain(&near(by), style);
    if by == 0 {
        return front;
    }
    // The power is written in the same base, as the rest is.
    let ten = if style.base == 10 {
        "10".into()
    } else {
        style.base.to_string()
    };
    format!("{front}×{ten}{}", above(by))
}

fn size(size: &Rational, style: &Style) -> String {
    if size.is_zero() {
        return plain(size, style);
    }
    match style.form {
        Form::Fixed => plain(size, style),
        Form::Scientific => scientific(size, style, 1),
        Form::Engineering => scientific(size, style, 3),
        Form::Auto => {
            let kept = size * power(style.base, style.places.into());
            let tiny = *size < power(style.base, -5) && !kept.is_integer();
            let places = match style.base {
                2..10 => 64,
                _ if size.is_integer() => LONGEST_WHOLE,
                _ => LONGEST,
            };
            let huge = size.clone() >= power(style.base, places);
            if tiny || huge {
                scientific(size, style, 1)
            } else {
                plain(size, style)
            }
        }
    }
}

fn real(r: &Rational, style: &Style) -> String {
    let text = size(&r.clone().abs(), style);
    let nothing = !text.contains(|c: char| c != '0' && c != '.');
    if *r < 0 && !nothing {
        format!("−{text}")
    } else {
        text
    }
}

pub fn show(n: &Num, style: &Style) -> String {
    let c = match n {
        Num::Exact(r) => return real(r, style),
        Num::Near(c) => c,
    };
    let part = |f: &rug::Float| f.to_rational().unwrap_or_default();
    let (re, im) = (part(c.real()), part(c.imag()));
    if im.is_zero() {
        return real(&re, style);
    }
    let least = power(style.base, -i64::from(style.places)) / 2u32;
    let hidden = |r: &Rational| style.form != Form::Scientific && r.clone().abs() < least;
    let mut out = String::new();
    if !re.is_zero() && !hidden(&re) {
        out = real(&re, style);
        if hidden(&im) {
            return out;
        }
    }
    let written = size(&im.clone().abs(), style);
    match im.cmp0() {
        Ordering::Less => out.push('−'),
        _ if !out.is_empty() => out.push('+'),
        _ => {}
    }
    if written != "1" {
        out.push_str(&written);
    }
    out.push('i');
    out
}

/// As a fraction, if it is a handy one.
pub fn fraction(n: &Num) -> Option<String> {
    let Num::Exact(r) = n else { return None };
    if r.is_integer() || *r.denom() > 100_000 || r.numer().significant_bits() > 60 {
        return None;
    }
    let sign = if *r < 0 { "−" } else { "" };
    let r = r.clone().abs();
    let (whole, rest) = r.numer().div_rem_floor_ref(r.denom()).complete();
    let short = format!("{sign}{}/{}", r.numer(), r.denom());
    Some(if whole > 0 {
        format!("{short} = {sign}{whole} {rest}/{}", r.denom())
    } else {
        short
    })
}

/// Whether nothing is lost when it is written in this style.
pub fn is_exact(n: &Num, style: &Style) -> bool {
    let Num::Exact(r) = n else { return false };
    let text = real(r, style);
    let kept = r * power(style.base, style.places.into());
    if !text.contains('×') {
        return kept.is_integer();
    }
    let digits = r.numer().to_string_radix(style.base as i32);
    r.is_integer() && digits.trim_start_matches('-').trim_end_matches('0').len() <= style.places as usize + 1
}
