//! What is on the keys. Each is `label`, or `label|what it types|its name`.

use crate::Key;

const BASIC: &[&str] = &[
    "C|:clear|Clear  √||Square root  x²|²|Square  xʸ|^|Power  ⌫|:back|Remove the last",
    "7  8  9  ÷||Divide  (||Open bracket",
    "4  5  6  ×||Multiply  )||Close bracket",
    "1  2  3  −||Subtract  %||Percent",
    "0  .||Point  ans||Last answer  +||Add  =|:solve|Work it out",
];

const SCIENCE: &[&str] = &[
    "inv|:inverse|Inverse functions  sin|sin(|Sine  cos|cos(|Cosine  tan|tan(|Tangent  ln|ln(|Natural logarithm  log|log(|Logarithm",
    "sinh|sinh(|Hyperbolic sine  cosh|cosh(|Hyperbolic cosine  tanh|tanh(|Hyperbolic tangent  eˣ|e^|Power of e  10ˣ|10^|Power of ten  ʸ√|root(|Root of any degree",
    "π||Pi  e||Euler's number  i||Imaginary unit  n!|!|Factorial  |x||abs(|Size without the sign  1/x|⁻¹|Inverse",
    "nCr|ncr(|Ways to choose  nPr|npr(|Ways to line up  mod| mod |Rest of a division  ×10ˣ|E|Times a power of ten  a×b|:factor|Factors  ;||Next value",
];

const INVERSE: &[&str] = &[
    "inv|:inverse|Inverse functions  sin⁻¹|asin(|Inverse sine  cos⁻¹|acos(|Inverse cosine  tan⁻¹|atan(|Inverse tangent  eˣ|e^|Power of e  10ˣ|10^|Power of ten",
    "sinh⁻¹|asinh(|Inverse hyperbolic sine  cosh⁻¹|acosh(|Inverse hyperbolic cosine  tanh⁻¹|atanh(|Inverse hyperbolic tangent  ln|ln(|Natural logarithm  log₂|log₂(|Logarithm in base 2  ∛||Cube root",
    "φ||Golden ratio  τ||Tau  re|re(|Real part  im|im(|Imaginary part  arg|arg(|Direction  conj|conj(|Conjugate",
    "⌊x⌋|floor(|Round down  ⌈x⌉|ceil(|Round up  [x]|round(|Round  int|int(|Part before the point  frac|frac(|Part behind the point  =|=|Give a name",
];

const BITS: &[&str] = &[
    "A  B  C  D  E  F",
    "and| and |Both  or| or |Either  xor| xor |One of them  nand| nand |Not both  nor| nor |Neither  xnor| xnor |The same",
    "not|not |The other way  twos|twos(|Two's complement  «||Move left  »||Move right  ⋙||Move right without the sign  mod| mod |Rest of a division",
    "rol|rol(|Turn left  ror|ror(|Turn right  bswap|bswap(|Bytes in the other order  a×b|:factor|Factors  char|:char|Code of a character  ;||Next value",
];

fn key(text: &str, small: bool) -> Key {
    // |x| has the mark that the parts are cut at.
    let (label, rest) = match text.strip_prefix("|x|") {
        Some(rest) => ("|x|", rest),
        None => text
            .split_once('|')
            .map_or((text, ""), |(label, rest)| (label, rest)),
    };
    let (types, name) = rest
        .trim_start_matches(|c| label == "|x|" && c == '|')
        .split_once('|')
        .unwrap_or(("", label));
    let look = match label {
        _ if small => "small",
        "=" => "main",
        _ if label.bytes().all(|b| b.is_ascii_digit() || b == b'.') => "digit",
        _ => "sign",
    };
    Key {
        label: label.into(),
        types: if types.is_empty() { label } else { types }.into(),
        name: name.into(),
        look: look.into(),
    }
}

fn rows(rows: &[&str], small: bool) -> Vec<Vec<Key>> {
    let row = |row: &&str| row.split("  ").map(|text| key(text, small)).collect();
    rows.iter().map(row).collect()
}

pub fn extra(mode: i32, inverse: bool) -> Vec<Vec<Key>> {
    match mode {
        1 if inverse => rows(INVERSE, true),
        1 => rows(SCIENCE, true),
        2 => rows(BITS, true),
        _ => Vec::new(),
    }
}

pub fn pad(mode: i32) -> Vec<Vec<Key>> {
    if mode == 3 { Vec::new() } else { rows(BASIC, false) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_even_and_keys_are_named() {
        for (mode, inverse) in [(0, false), (1, false), (1, true), (2, false)] {
            for row in extra(mode, inverse) {
                assert_eq!(row.len(), 6);
                assert!(row.iter().all(|k| !k.name.is_empty() && !k.types.is_empty()));
            }
        }
        assert!(pad(0).iter().all(|row| row.len() == 5));
        let size = &extra(1, false)[2][4];
        assert_eq!((size.label.as_str(), size.types.as_str()), ("|x|", "abs("));
        assert_eq!(size.name, "Size without the sign");
    }
}
