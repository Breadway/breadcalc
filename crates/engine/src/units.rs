//! Units, and what they are worth in the first one of their kind.

use std::sync::{LazyLock, PoisonError, RwLock};

use rug::Rational;

use crate::num::{Num, Res, fail, pi};

pub struct Unit {
    pub kind: &'static str,
    pub title: String,
    /// How it can be written. The first is used for answers.
    pub names: Vec<String>,
    worth: Num,
    /// Added before multiplying, for temperatures.
    offset: Num,
    /// More of it is less, as with litres for 100 km.
    inverse: bool,
}

/// `Title: names, with commas = worth`
const TABLE: &[(&str, &str)] = &[
    (
        "Length",
        "Metres: m, meter, meters, metre, metres = 1
Kilometres: km, kms, kilometer, kilometers, kilometre, kilometres = 1000
Centimetres: cm, cms, centimeter, centimeters, centimetre, centimetres = 0.01
Millimetres: mm, millimeter, millimeters, millimetre, millimetres = 0.001
Micrometres: μm, µm, um, micrometer, micrometers, micrometre, micrometres, micron, microns = 1/1000000
Nanometres: nm, nanometer, nanometers, nanometre, nanometres = 1/1000000000
Ångströms: Å, angstrom, angstroms = 1/10000000000
Inches: in, inch, inches = 0.0254
Feet: ft, foot, feet = 0.3048
Yards: yd, yard, yards = 0.9144
Miles: mi, mile, miles = 1609.344
Mils: mil, mils, thou = 0.0000254
Nautical miles: nmi, nautical mile, nautical miles = 1852
Cables: cb, cable, cables = 219.456
Fathoms: ftm, fathom, fathoms = 1.8288
Furlongs: furlong, furlongs = 201.168
Chains: chain, chains = 20.1168
Points: pt, pts, point, points = 0.0254/72
Rack units: U, rack unit, rack units = 0.04445
Astronomical units: au, AU = 149597870700
Light years: ly, lightyear, lightyears, light year, light years = 9460730472580800
Parsecs: pc, parsec, parsecs = 30856775814913673",
    ),
    (
        "Area",
        "Square metres: m², m^2, sqm, square meters, square metres = 1
Square kilometres: km², km^2, square kilometers, square kilometres = 1000000
Square centimetres: cm², cm^2, square centimeters, square centimetres = 0.0001
Square millimetres: mm², mm^2, square millimeters, square millimetres = 0.000001
Hectares: ha, hectare, hectares = 10000
Acres: acre, acres = 4046.8564224
Square miles: mi², mi^2, square miles = 2589988.110336
Square yards: yd², yd^2, square yards = 0.83612736
Square feet: ft², ft^2, sqft, square feet = 0.09290304
Square inches: in², in^2, square inches = 0.00064516",
    ),
    (
        "Volume",
        "Litres: L, l, liter, liters, litre, litres = 1
Millilitres: mL, ml, cm³, cm^3, cc, milliliter, milliliters, millilitre, millilitres = 0.001
Microlitres: μL, µL, uL, mm³, mm^3 = 0.000001
Cubic metres: m³, m^3, cubic meters, cubic metres = 1000
US gallons: gal, gallon, gallons = 3.785411784
US quarts: qt, quart, quarts = 0.946352946
US pints: pt, pint, pints = 0.473176473
US cups: us cup, us cups = 0.2365882365
US fluid ounces: fl oz, floz, fluid ounce, fluid ounces = 0.0295735295625
British gallons: imp_gal, imp_gallon, imp_gallons, imp gal = 4.54609
British pints: imp_pt, imp_pint, imp_pints, imp pt = 0.56826125
British fluid ounces: imp_floz, imp fl oz = 0.0284130625
Metric cups: cup, cups, cp = 0.25
Tablespoons: tbsp, tablespoon, tablespoons = 0.015
Teaspoons: tsp, teaspoon, teaspoons = 0.005
Cubic feet: ft³, ft^3, cubic feet = 28.316846592
Cubic inches: in³, in^3, cubic inches = 0.016387064
Oil barrels: bbl = 158.987294928",
    ),
    (
        "Mass",
        "Kilograms: kg, kgs, kilogram, kilograms, kilogramme, kilogrammes = 1
Grams: g, gram, grams, gramme, grammes = 0.001
Milligrams: mg, milligram, milligrams, milligramme, milligrammes = 0.000001
Micrograms: μg, µg, ug, microgram, micrograms, microgramme, microgrammes = 1/1000000000
Tonnes: t, tonne, tonnes = 1000
Pounds: lb, lbs, pound, pounds = 0.45359237
Ounces: oz, ounce, ounces = 0.028349523125
Troy ounces: ozt, troy ounce, troy ounces = 0.0311034768
Stone: st, stone, stones = 6.35029318
US tons: us ton, us tons, short ton, short tons = 907.18474
British tons: imp ton, imp tons, long ton, long tons = 1016.0469088
Carats: ct, carat, carats = 0.0002",
    ),
    (
        "Speed",
        "Metres a second: m/s, mps, meters per second, metres per second = 1
Kilometres an hour: km/h, kmh, kph, kmph, kilometers per hour, kilometres per hour = 1/3.6
Miles an hour: mph, mi/h, miph, milesph, miles per hour = 0.44704
Feet a second: ft/s, fps, feetps, feet per second = 0.3048
Knots: kn, kt, nd, knot, knots = 1852/3600",
    ),
    (
        "Time",
        "Seconds: s, sec, secs, second, seconds = 1
Milliseconds: ms, millisecond, milliseconds = 0.001
Microseconds: μs, µs, us, microsecond, microseconds = 0.000001
Nanoseconds: ns, nanosecond, nanoseconds = 1/1000000000
Minutes: min, mins, minute, minutes = 60
Hours: h, hr, hrs, hour, hours = 3600
Days: d, day, days = 86400
Weeks: week, weeks = 604800
Fortnights: fortnight, fortnights = 1209600
Months: month, months = 2629800
Years: yr, year, years = 31557600
Decades: decade, decades = 315576000
Centuries: century, centuries = 3155760000",
    ),
    (
        "Temperature",
        "Celsius: °C, ˚C, degC, C, c, celsius = 1 + 273.15
Fahrenheit: °F, ˚F, degF, F, f, fahrenheit = 5/9 + 459.67
Kelvin: K, k, kelvin = 1
Rankine: °R, ˚R, °Ra, ˚Ra, degR, R, r, rankine = 5/9",
    ),
    (
        "Angle",
        "Degrees: °, ˚, deg, degree, degrees = 1
Radians: rad, radian, radians = 180/π
Gradians: grad, gradian, gradians, gon = 0.9
Turns: turn, turns = 360
Minutes of arc: arcmin, arcminute, arcminutes = 1/60
Seconds of arc: arcsec, arcsecond, arcseconds = 1/3600",
    ),
    (
        "Frequency",
        "Hertz: Hz, hertz = 1
Kilohertz: kHz, kilohertz = 1000
Megahertz: MHz, megahertz = 1000000
Gigahertz: GHz, gigahertz = 1000000000
Terahertz: THz, terahertz = 1000000000000
Turns a minute: rpm = 1/60",
    ),
    (
        "Energy",
        "Joules: J, joule, joules = 1
Kilojoules: kJ, KJ, kilojoule, kilojoules = 1000
Megajoules: MJ, megajoule, megajoules = 1000000
Watt hours: Wh, watt-hour, watthour = 3600
Kilowatt hours: kWh, kwh, kilowatt-hour, kilowatthour = 3600000
Calories: cal, calorie, calories = 4.184
Kilocalories: kcal, kilocalorie, kilocalories = 4184
British thermal units: BTU, btu = 1055.05585262
Ergs: erg, ergs = 1/10000000
Electronvolts: eV, ev, electronvolt, electronvolts = 1.602176634/10000000000000000000
Foot-pounds: ft-lb, ft-lbs, foot-pound, foot-pounds = 1.3558179483314004",
    ),
    (
        "Power",
        "Watts: W, watt, watts = 1
Milliwatts: mW, milliwatt, milliwatts = 0.001
Kilowatts: kW, kilowatt, kilowatts = 1000
Megawatts: MW, megawatt, megawatts = 1000000
Horsepower: hp, horsepower = 745.69987158227022
Metric horsepower: PS = 735.49875
BTU an hour: BTU/h, btu/h = 1055.05585262/3600",
    ),
    (
        "Force",
        "Newtons: N, newton, newtons = 1
Kilonewtons: kN, kilonewton, kilonewtons = 1000
Kilograms of force: kgf = 9.80665
Pounds of force: lbf = 4.4482216152605
Dynes: dyn, dyne, dynes = 0.00001",
    ),
    (
        "Pressure",
        "Pascals: Pa, pascal, pascals = 1
Hectopascals: hPa, hectopascal, hectopascals = 100
Kilopascals: kPa, kilopascal, kilopascals = 1000
Megapascals: MPa, megapascal, megapascals = 1000000
Bars: bar, bars = 100000
Millibars: mbar, millibar, millibars = 100
Atmospheres: atm, atmosphere, atmospheres, standard atmosphere = 101325
Millimetres of mercury: mmHg, millimeter of mercury = 133.322387415
Inches of mercury: inHg, inch of mercury = 3386.388640341
Pounds a square inch: psi, pound per square inch = 4.4482216152605/0.00064516",
    ),
    (
        "Fuel",
        "Litres for 100 km: L/100km, l/100km = ~100
Kilometres a litre: km/L, km/l = 1
Miles a US gallon: mpg = 1.609344/3.785411784
Miles a British gallon: imp_mpg, imp mpg = 1.609344/4.54609",
    ),
    (
        "Data",
        "Bits: bit, bits, b = 1/8\nNibbles: nibble, nibbles = 1/2\nBytes: B, byte, bytes = 1",
    ),
    (
        "Data rate",
        "Bits a second: bit/s, bps = 1/8\nBytes a second: B/s = 1",
    ),
];

fn fraction(text: &str) -> Num {
    let decimal = |text: &str| {
        let (whole, part) = text.split_once('.').unwrap_or((text, ""));
        let digits: Rational = format!("{whole}{part}").parse().expect("digits");
        digits / Rational::from(rug::Integer::from(rug::Integer::u_pow_u(10, part.len() as u32)))
    };
    match text.trim().split_once('/') {
        Some((a, "π")) => Num::Exact(decimal(a)).div(&pi().into()).expect("not zero"),
        Some((a, b)) => Num::Exact(decimal(a) / decimal(b)),
        None => Num::Exact(decimal(text.trim())),
    }
}

fn read(kind: &'static str, line: &str) -> Unit {
    let (title, rest) = line.split_once(": ").expect("a title");
    let (names, worth) = rest.rsplit_once(" = ").expect("a worth");
    let (worth, offset) = worth.split_once(" + ").unwrap_or((worth, "0"));
    let inverse = worth.starts_with('~');
    Unit {
        kind,
        title: title.into(),
        names: names.split(", ").map(str::to_owned).collect(),
        worth: fraction(worth.trim_start_matches('~')),
        offset: fraction(offset),
        inverse,
    }
}

pub static UNITS: LazyLock<Vec<Unit>> = LazyLock::new(|| {
    let mut units: Vec<Unit> = TABLE
        .iter()
        .flat_map(|(kind, lines)| lines.lines().map(|line| read(kind, line)))
        .collect();
    let steps = "Kilo Mega Giga Tera Peta Exa Zetta Yotta".split(' ');
    let twos = "Kibi Mebi Gibi Tebi Pebi Exbi Zebi Yobi".split(' ');
    for (steps, by, small) in [(steps.collect::<Vec<_>>(), 1000, ""), (twos.collect(), 1024, "i")] {
        for (n, step) in steps.iter().enumerate() {
            let times = Rational::from(rug::Integer::from(rug::Integer::u_pow_u(by, n as u32 + 1)));
            let low = step.to_lowercase();
            let first = &step[..1];
            for (name, sign, bits) in [("bit", "b", 8), ("byte", "B", 1)] {
                let mut names = vec![
                    format!("{first}{small}{sign}"),
                    format!("{low}{name}"),
                    format!("{low}{name}s"),
                ];
                if (n, by) == (0, 1000) {
                    names.insert(0, format!("k{sign}"));
                }
                let worth = Num::Exact(times.clone() / bits);
                let rate = |n: &String| format!("{n}/s");
                units.push(Unit {
                    kind: "Data rate",
                    title: format!("{step}{name}s a second"),
                    names: names
                        .iter()
                        .map(rate)
                        .chain((bits == 8).then(|| format!("{first}{small}bps")))
                        .collect(),
                    worth: worth.clone(),
                    offset: 0.into(),
                    inverse: false,
                });
                units.push(Unit {
                    kind: "Data",
                    title: format!("{step}{name}s"),
                    names,
                    worth,
                    offset: 0.into(),
                    inverse: false,
                });
            }
        }
    }
    units
});

/// There are only currencies once their rates are known.
static MONEY: RwLock<Vec<&'static Unit>> = RwLock::new(Vec::new());

pub fn currencies() -> Vec<&'static Unit> {
    MONEY.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Take what one euro is worth, as code, name and decimal number. They stay in
/// memory for good, so this is for once a day and not more.
pub fn set_rates<'a>(rates: impl Iterator<Item = (&'a str, &'a str, &'a str)>) {
    let mut money = Vec::new();
    for (code, title, rate) in rates {
        let plain = rate.bytes().all(|b| b.is_ascii_digit() || b == b'.') && rate.matches('.').count() < 2;
        if !plain || !rate.bytes().any(|b| (b'1'..=b'9').contains(&b)) {
            continue;
        }
        let sign = [
            ("EUR", "€"),
            ("USD", "$"),
            ("GBP", "£"),
            ("JPY", "¥"),
            ("INR", "₹"),
            ("KRW", "₩"),
        ];
        let sign = sign
            .iter()
            .find(|(c, _)| *c == code)
            .map(|(_, s)| (*s).to_owned());
        let Ok(worth) = Num::from(1).div(&fraction(rate)) else {
            continue;
        };
        money.push(&*Box::leak(Box::new(Unit {
            kind: "Currency",
            title: title.into(),
            names: [code.to_owned(), code.to_lowercase()]
                .into_iter()
                .chain(sign)
                .collect(),
            worth,
            offset: 0.into(),
            inverse: false,
        })));
    }
    *MONEY.write().unwrap_or_else(PoisonError::into_inner) = money;
}

/// Every unit called `name`. `pt` is both a length and a volume.
pub fn named(name: &str) -> Vec<&'static Unit> {
    // As sums are written: km÷h.
    let name = &name.replace('÷', "/").replace('−', "-");
    let exact = |u: &&Unit| u.names.iter().any(|n| n == name);
    let units: Vec<_> = UNITS.iter().chain(currencies()).filter(exact).collect();
    // Short names differ by their capitals: Mb and MB.
    if !units.is_empty() || name.len() < 4 {
        return units;
    }
    let alike = |u: &&Unit| u.names.iter().any(|n| n.eq_ignore_ascii_case(name));
    UNITS.iter().filter(alike).collect()
}

impl Unit {
    pub fn symbol(&self) -> &str {
        &self.names[0]
    }

    fn base(&self, amount: &Num) -> Res<Num> {
        if self.inverse {
            return self.worth.div(amount);
        }
        amount.add(&self.offset)?.mul(&self.worth)
    }

    pub fn convert(&self, amount: &Num, to: &Unit) -> Res<Num> {
        if self.kind != to.kind {
            return Err(format!(
                "{} cannot become {}",
                self.title,
                to.title.to_lowercase()
            ));
        }
        if std::ptr::eq(self, to) {
            return Ok(amount.clone());
        }
        let base = self.base(amount)?;
        if to.inverse {
            return to.worth.div(&base);
        }
        base.div(&to.worth)?.sub(&to.offset)
    }
}

/// The two parts of `text`, which ends in a unit. The longest name wins, and
/// the number may touch it.
fn ending(text: &str) -> Vec<(&str, &'static Unit)> {
    let ends = text.char_indices().map(|(at, _)| at).filter(|at| *at > 0);
    for at in ends {
        let (front, name) = text.split_at(at);
        let before = front.chars().next_back();
        let first = name.chars().next();
        let apart = !before.is_some_and(char::is_alphabetic) || !first.is_some_and(char::is_alphabetic);
        if !apart || first.is_some_and(char::is_whitespace) {
            continue;
        }
        let units = named(name);
        if !units.is_empty() {
            return units.into_iter().map(|u| (front.trim_end(), u)).collect();
        }
    }
    Vec::new()
}

/// `5 ft 3 in` in the unit `to`. `value` works out the numbers.
pub fn amount(text: &str, to: &Unit, value: &dyn Fn(&str) -> Res<Num>) -> Res<Num> {
    let parts = ending(text.trim());
    let Some((front, unit)) = parts.iter().find(|(_, u)| u.kind == to.kind).or(parts.first()) else {
        return Err(format!(
            "Say what unit it is in, such as 5 {} to {}",
            to.symbol(),
            to.symbol()
        ));
    };
    // Only a plain number can follow another amount.
    let digits = front.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    if !digits.trim().is_empty()
        && digits.len() < front.len()
        && ending(digits.trim()).iter().any(|(_, u)| u.kind == unit.kind)
    {
        if to.offset != 0.into() || to.inverse {
            return fail("These cannot be added up");
        }
        let small = unit.convert(&value(&front[digits.len()..])?, to)?;
        let big = amount(digits, to, value)?;
        return if digits.trim_start().starts_with(['-', '−']) {
            big.sub(&small)
        } else {
            big.add(&small)
        };
    }
    unit.convert(&value(front)?, to)
}
