# breadcalc

The calculator for Bread OS. In menus it is simply called Calculator. Rust and
Slint, following the Bread UI Standard and the colours of Knead or the wallpaper.

## What it does

- **Exact sums.** Fractions stay fractions, so 0.1 + 0.2 is 0.3 and 1/3 × 3 is 1.
  Roots, logarithms and the like are kept to about 120 digits.
- **Whole sums as they are written**, with the answer shown while typing:
  `2(3+4)`, `100 + 20%`, `20% of 80`, `12 times 12`, `sin²45`, `√2`, `|3−5|`, `5!`, `2×10³`.
- **Science:** trigonometry in degrees, radians or gradians, complex numbers,
  statistics, combinations, primes and factors, gamma, erf, zeta and more.
- **Bits:** bases 2, 8, 10 and 16, words of 8 to 64 bits, and bits to click on.
- **Money:** the ten financial functions, as forms.
- **Units:** `5 ft 3 in to cm`, `100 km/h to mph`, `10 USD to EUR`.
- **Names and functions of your own:** `rate = 5%`, `tax(x) = x × (1 + rate)`.
- **History**, to use sums and answers again. `ans` is the last answer.

Σ or Ctrl+K lists every function and constant. Alt+1 to 5 changes the page, and
Up and Down go through earlier sums. `breadcalc --sum "1/3 + 1/4"` prints an answer.

## Exchange rates

These come from the European Central Bank and the United Nations. They are asked
for only when money is converted, and at most once a day. Nothing else uses the
network.

## Compared with GNOME's calculator

It has every operation, function and constant that one has. CI runs the sums
from GNOME's own tests against it. The few answers that differ on purpose are
listed with the reason in `crates/engine/tests/gnome.rs`.

## Files

- `~/.local/state/breadcalc/state.json`: settings, names and history
- `~/.cache/breadcalc/rates.json`: exchange rates

## Building

    cargo build --release

This needs GMP, MPFR, MPC and fontconfig. `crates/engine` is the sums without a
window.

## License

The source code in this repository is licensed under the MIT License; see
[LICENSE](LICENSE).

Third-party components and their licences are listed in
[THIRD_PARTY.md](THIRD_PARTY.md).
