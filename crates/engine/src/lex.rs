//! Cuts what was typed into numbers, names and signs.

use rug::{Integer, Rational, ops::Pow};

use crate::num::{Num, Res, fail};

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Num(Num),
    Name(String),
    /// A number written small above the line, or below it.
    Above(i64),
    Below(i64),
    Sign(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: Kind,
    /// Nothing is between it and the one before.
    pub close: bool,
}

pub struct Rules<'a> {
    pub base: u32,
    pub known: &'a dyn Fn(&str) -> bool,
    /// Named by the user. Then `2k` is two times k, and not 2000.
    pub own: &'a dyn Fn(&str) -> bool,
}

/// Longer signs come before the ones they start with.
const SIGNS: &[(&str, &str)] = &[
    ("\\cdot", "*"),
    ("\\times", "*"),
    ("\\div", "/"),
    (">>>", ">>>"),
    ("<<", "<<"),
    (">>", ">>"),
    ("**", "^"),
    ("«", "<<"),
    ("≪", "<<"),
    ("»", ">>"),
    ("≫", ">>"),
    ("⋙", ">>>"),
    ("+", "+"),
    ("-", "-"),
    ("−", "-"),
    ("–", "-"),
    ("*", "*"),
    ("×", "*"),
    ("·", "*"),
    ("⋅", "*"),
    ("/", "/"),
    ("÷", "/"),
    ("∕", "/"),
    ("^", "^"),
    ("%", "%"),
    ("!", "!"),
    ("(", "("),
    (")", ")"),
    ("[", "["),
    ("]", "]"),
    ("{", "{"),
    ("}", "}"),
    ("⌊", "⌊"),
    ("⌋", "⌋"),
    ("⌈", "⌈"),
    ("⌉", "⌉"),
    ("|", "|"),
    ("√", "√"),
    ("∛", "∛"),
    ("∜", "∜"),
    ("∧", "and"),
    ("&", "and"),
    ("⊼", "nand"),
    ("∨", "or"),
    ("⊽", "nor"),
    ("⊻", "xor"),
    ("⊕", "xor"),
    ("⊙", "xnor"),
    ("¬", "not"),
    ("~", "not"),
    ("=", "="),
    (";", ";"),
    (",", ","),
    ("@", "@"),
];

const WORDS: &[&str] = &["and", "nand", "or", "nor", "xor", "xnor", "not", "mod"];

/// Signs as people say them. They only count after a value, so that a name of
/// the user's own may be the same.
const SAID: &[(&str, &str, &str)] = &[
    ("plus", "", "+"),
    ("minus", "", "-"),
    ("times", "", "*"),
    ("multiplied", "by", "*"),
    ("divided", "by", "/"),
];

const FRACTIONS: &[(char, i64, i64)] = &[
    ('½', 1, 2),
    ('⅓', 1, 3),
    ('⅔', 2, 3),
    ('¼', 1, 4),
    ('¾', 3, 4),
    ('⅕', 1, 5),
    ('⅖', 2, 5),
    ('⅗', 3, 5),
    ('⅘', 4, 5),
    ('⅙', 1, 6),
    ('⅚', 5, 6),
    ('⅐', 1, 7),
    ('⅛', 1, 8),
    ('⅜', 3, 8),
    ('⅝', 5, 8),
    ('⅞', 7, 8),
    ('⅑', 1, 9),
    ('⅒', 1, 10),
];

/// Digits of any script count.
fn digit(c: char) -> Option<u32> {
    const ZEROS: [u32; 7] = [0x660, 0x6f0, 0x7c0, 0x966, 0x9e6, 0xe50, 0xff10];
    if c.is_ascii() {
        return c.to_digit(36);
    }
    let zero = ZEROS.iter().find(|z| (**z..**z + 10).contains(&(c as u32)))?;
    Some(c as u32 - zero)
}

fn place(row: &str, c: char) -> Option<i64> {
    row.chars().position(|d| d == c).map(|n| n as i64)
}

fn above(c: char) -> Option<i64> {
    place("⁰¹²³⁴⁵⁶⁷⁸⁹", c)
}

fn below(c: char) -> Option<i64> {
    place("₀₁₂₃₄₅₆₇₈₉", c)
}

fn prefix(c: char) -> Option<i32> {
    Some(match c {
        'T' => 12,
        'G' => 9,
        'M' => 6,
        'k' => 3,
        'd' => -1,
        'c' => -2,
        'm' => -3,
        'u' | 'µ' | 'μ' => -6,
        'n' => -9,
        'p' => -12,
        _ => return None,
    })
}

fn power(base: u32, by: i32) -> Rational {
    Rational::from(base).pow(by)
}

/// Letters of names, with the small ones of `mₑ`.
fn letter(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

struct Lexer<'a> {
    text: Vec<char>,
    at: usize,
    rules: &'a Rules<'a>,
}

impl Lexer<'_> {
    fn peek(&self, ahead: usize) -> Option<char> {
        self.text.get(self.at + ahead).copied()
    }

    /// How many characters from `from` on pass.
    fn run(&self, from: usize, pass: impl Fn(char) -> bool) -> usize {
        self.text[from.min(self.text.len())..]
            .iter()
            .take_while(|c| pass(**c))
            .count()
    }

    fn small(&mut self, read: fn(char) -> Option<i64>) -> Res<i64> {
        let mut n = 0i64;
        while let Some(d) = self.peek(0).and_then(read) {
            n = n
                .checked_mul(10)
                .and_then(|n| n.checked_add(d))
                .ok_or("That number is too big here")?;
            self.at += 1;
        }
        Ok(n)
    }

    /// Digits with at most one point.
    fn digits(&mut self, base: u32) -> Option<Rational> {
        let (mut whole, mut places, mut point, mut any) = (Integer::new(), 0, false, false);
        while let Some(c) = self.peek(0) {
            if (c == '.' || c == '٫') && !point {
                point = true;
            } else if let Some(d) = digit(c).filter(|d| *d < base) {
                whole = whole * base + d;
                places += i32::from(point);
                any = true;
            } else {
                break;
            }
            self.at += 1;
        }
        any.then(|| Rational::from(whole) * power(base, -places))
    }

    /// A base written small behind a number: `FF₁₆`.
    fn based(&mut self) -> Option<Res<Num>> {
        let start = self.at;
        // Only digits up to F, unless it starts with one: `log₃₆` is not a number.
        let most = if self.peek(0)?.is_ascii_digit() { 36 } else { 16 };
        let length = self.run(start, |c| digit(c).is_some_and(|d| d < most) || c == '.');
        let marks = self.run(start + length, |c| below(c).is_some());
        if length == 0 || marks == 0 {
            return None;
        }
        self.at = start + length;
        let base = self.small(below).ok().and_then(|b| u32::try_from(b).ok());
        let end = self.at;
        self.at = start;
        let base = base.filter(|b| (2..=36).contains(b));
        let mut text: String = self.text[start..start + length].iter().collect();
        text.make_ascii_lowercase();
        let named = [("0b", 2), ("0o", 8), ("0x", 16)];
        if let Some(base) = base
            && let Some((name, _)) = named.iter().find(|(n, _)| text.starts_with(n))
            && named.contains(&(name, base))
        {
            self.at += 2;
        }
        let value = base
            .and_then(|b| self.digits(b))
            .filter(|_| self.at == start + length);
        if let Some(value) = value {
            self.at = end;
            return Some(Ok(Num::Exact(value)));
        }
        self.at = start;
        let number = self.text[start].is_ascii_digit();
        number.then(|| fail("Those digits do not fit that number base"))
    }

    fn number(&mut self) -> Res<Num> {
        let named = match (self.peek(0), self.peek(1)) {
            (Some('0'), Some('x' | 'X')) => Some(16),
            (Some('0'), Some('o' | 'O')) => Some(8),
            // In base 16 these are digits.
            (Some('0'), Some('b' | 'B')) if self.rules.base != 16 => Some(2),
            _ => None,
        };
        if let Some(base) = named {
            self.at += 2;
            let value = self.digits(base).ok_or("A number is not finished")?;
            if self.peek(0).and_then(digit).is_some() {
                return fail("Those digits do not fit that number base");
            }
            return Ok(Num::Exact(value));
        }
        let base = self.rules.base;
        let mut value = self.digits(base).ok_or("A number is not finished")?;
        if let Some(c) = self.peek(0).filter(|c| digit(*c).is_some_and(|d| d < 10)) {
            return Err(format!("{c} is not a digit in base {base}"));
        }
        if base != 10 {
            return Ok(Num::Exact(value));
        }
        // 1,234,567
        while self.peek(0) == Some(',') {
            let start = self.at + 1;
            if self.run(start, |c| c.is_ascii_digit()) != 3 || value.clone().abs() >= power(10, 60) {
                break;
            }
            if !value.is_integer() {
                break;
            }
            self.at = start;
            value = value * 1000u32 + self.digits(10).ok_or("A number is not finished")?;
        }
        if let Some(c) = self.peek(0)
            && let Some((_, a, b)) = FRACTIONS.iter().find(|(f, ..)| *f == c)
        {
            self.at += 1;
            return Ok(Num::Exact(value + Rational::from((*a, *b))));
        }
        if matches!(self.peek(0), Some('E' | 'e')) {
            let signed = matches!(self.peek(1), Some('+' | '-' | '−'));
            let from = self.at + 1 + usize::from(signed);
            let length = self.run(from, |c| c.is_ascii_digit());
            if length > 0 {
                let minus = signed && self.peek(1) != Some('+');
                let text: String = self.text[from..from + length].iter().collect();
                self.at = from + length;
                let by: i32 = text
                    .parse()
                    .ok()
                    .filter(|n| *n <= 100_000)
                    .ok_or("That number is too big")?;
                return Ok(Num::Exact(value * power(10, if minus { -by } else { by })));
            }
        }
        if matches!(self.peek(0), Some('°' | '˚')) && !self.peek(1).is_some_and(letter) {
            self.at += 1;
            let mut step = 60;
            for marks in [['\'', '′', '’'], ['"', '″', '”']] {
                let start = self.at;
                self.at += self.run(start, char::is_whitespace);
                match self.digits(10) {
                    Some(part) if self.peek(0).is_some_and(|c| marks.contains(&c)) => {
                        value += part / step;
                        self.at += 1;
                    }
                    _ => self.at = start,
                }
                step *= 60;
            }
            return Ok(Num::Exact(value));
        }
        if let Some(c) = self.peek(0)
            && let Some(by) = prefix(c)
            && !self.peek(1).is_some_and(letter)
            && !(self.rules.own)(&c.to_string())
        {
            self.at += 1;
            // 4k7 is 4700, as on electronic parts.
            let start = self.at;
            if let Some(more) = self.digits(10).filter(|_| value.is_integer()) {
                value += more * power(10, -((self.at - start) as i32));
            }
            value *= power(10, by);
        }
        Ok(Num::Exact(value))
    }

    /// The sign that a word stands for here.
    fn said(&mut self, name: &str, before: Option<&Token>) -> Option<&'static str> {
        if !is_value(before) || (self.rules.known)(name) {
            return None;
        }
        let (_, second, sign) = SAID.iter().find(|(w, ..)| name.eq_ignore_ascii_case(w))?;
        if !second.is_empty() {
            let from = self.at + self.run(self.at, char::is_whitespace);
            let length = self.run(from, letter);
            let next: String = self.text[from..from + length].iter().collect();
            if !next.eq_ignore_ascii_case(second) {
                return None;
            }
            self.at = from + length;
        }
        Some(sign)
    }

    fn name(&mut self) -> String {
        let start = self.at;
        let full = self.run(start, |c| letter(c) || c.is_ascii_digit() || below(c).is_some());
        let take = |n: usize| self.text[start..start + n].iter().collect::<String>();
        // `atan2` and `μ₀` are names, but in `log10` and `y2` the number is
        // apart. A new name may have digits.
        let after = start + full + self.run(start + full, char::is_whitespace);
        let is_new =
            self.text.get(after) == Some(&'=') && self.text[..start].iter().all(|c| c.is_whitespace());
        let length = if is_new || (self.rules.known)(&take(full)) {
            full
        } else {
            self.run(start, letter)
        };
        self.at += length;
        take(length)
    }
}

/// Whether something can be added to this, or taken away from it.
fn is_value(token: Option<&Token>) -> bool {
    match token.map(|t| &t.kind) {
        Some(Kind::Sign(sign)) => [")", "%", "!", "|"].contains(sign),
        Some(_) => true,
        None => false,
    }
}

pub fn lex(text: &str, rules: &Rules) -> Res<Vec<Token>> {
    let mut lexer = Lexer {
        text: text.chars().collect(),
        at: 0,
        rules,
    };
    let mut tokens: Vec<Token> = Vec::new();
    let mut calls = Vec::new();
    while let Some(c) = lexer.peek(0) {
        let start = lexer.at;
        if c.is_whitespace() {
            lexer.at += 1;
            continue;
        }
        let close = start > 0 && !lexer.text[start - 1].is_whitespace();
        let kind = if let Some(based) = lexer.based() {
            Kind::Num(based?)
        } else if digit(c).is_some_and(|d| d < 10 || (d < rules.base && c.is_ascii_uppercase()))
            || (c == '.' && lexer.peek(1).and_then(digit).is_some())
        {
            // Between the arguments of a function, a comma is not part of a
            // number.
            if calls.contains(&true) {
                let end = lexer.text[start..]
                    .iter()
                    .position(|c| *c == ',')
                    .map(|n| start + n);
                let rest = end.map(|end| lexer.text.split_off(end));
                let read = lexer.number();
                lexer.text.extend(rest.into_iter().flatten());
                Kind::Num(read?)
            } else {
                Kind::Num(lexer.number()?)
            }
        } else if let Some((_, a, b)) = FRACTIONS.iter().find(|(f, ..)| *f == c) {
            lexer.at += 1;
            Kind::Num(Num::ratio(*a, *b))
        } else if above(c).is_some() || c == '⁻' {
            lexer.at += usize::from(c == '⁻');
            if lexer.peek(0).and_then(above).is_none() {
                return fail("A power is not finished");
            }
            let n = lexer.small(above)?;
            Kind::Above(if c == '⁻' { -n } else { n })
        } else if below(c).is_some() {
            Kind::Below(lexer.small(below)?)
        } else if letter(c) {
            let name = lexer.name();
            match WORDS.iter().find(|w| name.eq_ignore_ascii_case(w)) {
                Some(word) => Kind::Sign(word),
                // 20% of 80
                None if name == "of" => Kind::Sign("*"),
                None => match lexer.said(&name, tokens.last()) {
                    Some(sign) => Kind::Sign(sign),
                    None => Kind::Name(name),
                },
            }
        } else {
            let rest: String = lexer.text[start..].iter().take(8).collect();
            let Some((written, sign)) = SIGNS.iter().find(|(s, _)| rest.starts_with(s)) else {
                return Err(format!("“{c}” means nothing here"));
            };
            lexer.at += written.chars().count();
            match *sign {
                "(" => calls.push(matches!(
                    tokens.last(),
                    Some(Token {
                        kind: Kind::Name(_),
                        ..
                    })
                )),
                ")" => drop(calls.pop()),
                _ => {}
            }
            Kind::Sign(sign)
        };
        tokens.push(Token { kind, close });
    }
    Ok(tokens)
}
