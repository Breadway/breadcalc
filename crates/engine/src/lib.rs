//! The sums behind breadcalc. Fractions stay exact, so 0.1 + 0.2 is 0.3.

mod functions;
mod lex;
mod num;
mod parse;
mod show;
mod units;

use std::{
    cell::Cell,
    collections::BTreeMap,
    time::{Duration, Instant},
};

use rug::Integer;

pub use functions::{CONSTANTS, FUNCTIONS, factors};
pub use num::{Angle, Num, Res};
pub use show::{Form, Style, above, fraction, show};
pub use units::{UNITS, Unit, currencies, named, set_rates};

use lex::Rules;
use num::fail;
use parse::{Meaning, Node, Parser};

const DEEPEST: usize = 64;

#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub inputs: Vec<String>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub style: Style,
    pub angle: Angle,
    /// Bits of a whole number in `not` and its like.
    pub word: u32,
    pub values: BTreeMap<String, Num>,
    pub functions: BTreeMap<String, Function>,
    pub last: Num,
    /// Nothing may take longer than this.
    pub limit: Duration,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            style: Style::default(),
            angle: Angle::Degrees,
            word: 64,
            values: BTreeMap::new(),
            functions: BTreeMap::new(),
            last: 0.into(),
            limit: Duration::from_secs(2),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub value: Num,
    pub text: String,
    /// The unit, or nothing.
    pub unit: String,
    /// False if the text was rounded.
    pub exact: bool,
    /// What was given a name, or nothing.
    pub named: String,
}

struct Run<'a> {
    session: &'a Session,
    until: Instant,
    depth: Cell<usize>,
}

type Inputs = BTreeMap<String, Num>;

impl Run<'_> {
    fn value(&self, name: &str, inputs: &Inputs) -> Option<Num> {
        if let Some(value) = inputs.get(name).or_else(|| self.session.values.get(name)) {
            return Some(value.clone());
        }
        match name {
            "ans" => Some(self.session.last.clone()),
            "rand" => functions::random().ok(),
            _ => functions::constant(name),
        }
    }

    fn work_out(&self, text: &str, inputs: &Inputs) -> Res<Num> {
        let own = |name: &str| inputs.contains_key(name) || self.session.values.contains_key(name);
        let function = |name: &str| self.session.functions.contains_key(name) || functions::is_function(name);
        let known = |name: &str| self.value(name, inputs).is_some() || function(name);
        let rules = Rules {
            base: self.session.style.base,
            known: &known,
            own: &own,
        };
        let tokens = lex::lex(text, &rules)?;
        let meaning = |name: &str| {
            if own(name) {
                Meaning::Value
            } else if function(name) {
                Meaning::Function
            } else if self.value(name, inputs).is_some() {
                Meaning::Value
            } else {
                Meaning::Unknown
            }
        };
        self.eval(&Parser::new(&tokens, &meaning).all()?, inputs)
    }

    fn eval(&self, node: &Node, inputs: &Inputs) -> Res<Num> {
        if Instant::now() > self.until {
            return fail("This takes too long to work out");
        }
        match node {
            Node::Num(n) => Ok(n.clone()),
            Node::Name(name) => self
                .value(name, inputs)
                .ok_or_else(|| format!("{name} is not known")),
            Node::Minus(of) => Ok(self.eval(of, inputs)?.neg()),
            Node::Percent(of) => self.eval(of, inputs)?.div(&100.into()),
            Node::Not(of) => self.not(&self.eval(of, inputs)?),
            Node::Two(sign, a, b) => {
                let left = self.eval(a, inputs)?;
                let mut right = self.eval(b, inputs)?;
                // 100 + 5% is 105.
                if matches!(**b, Node::Percent(_)) && matches!(*sign, "+" | "-") {
                    right = left.mul(&right)?;
                }
                self.two(sign, &left, &right)
            }
            Node::Call(name, arguments) => {
                let arguments = arguments
                    .iter()
                    .map(|a| self.eval(a, inputs))
                    .collect::<Res<Vec<_>>>()?;
                self.call(name, &arguments)
            }
        }
    }

    fn call(&self, name: &str, arguments: &[Num]) -> Res<Num> {
        let Some(own) = self.session.functions.get(name) else {
            return functions::call(name, arguments, self.session.angle, self.session.word);
        };
        if own.inputs.len() != arguments.len() {
            return Err(format!("{name} needs {} values", own.inputs.len()));
        }
        if self.depth.get() >= DEEPEST {
            return Err(format!("{name} never ends"));
        }
        self.depth.set(self.depth.get() + 1);
        let inputs = own
            .inputs
            .iter()
            .cloned()
            .zip(arguments.iter().cloned())
            .collect();
        let out = self.work_out(&own.text, &inputs);
        self.depth.set(self.depth.get() - 1);
        out
    }

    fn not(&self, n: &Num) -> Res<Num> {
        let mask = functions::mask(self.session.word);
        Ok((mask.clone() ^ (n.whole()? & mask)).into())
    }

    fn two(&self, sign: &str, a: &Num, b: &Num) -> Res<Num> {
        match sign {
            "+" => return a.add(b),
            "-" => return a.sub(b),
            "*" => return a.mul(b),
            "/" => return a.div(b),
            "^" => return a.pow(b),
            "mod" => return a.modulo(b),
            _ => {}
        }
        let left = a.whole()?;
        if sign.starts_with(['<', '>']) {
            let by = u32::try_from(b.small()?).ok().filter(|n| *n <= 100_000);
            let by = by.ok_or("Bits can only move by 0 to 100000 places")?;
            return Ok(match sign {
                "<<" => left << by,
                ">>" => left >> by,
                _ => (left & functions::mask(self.session.word)) >> by,
            }
            .into());
        }
        let right = b.whole()?;
        let plain: Num = match sign {
            "and" | "nand" => left & right,
            "or" | "nor" => left | right,
            _ => left ^ right,
        }
        .into();
        if sign.starts_with('n') || sign == "xnor" {
            self.not(&plain)
        } else {
            Ok(plain)
        }
    }
}

fn is_name(name: &str) -> bool {
    let mut letters = name.chars();
    letters.next().is_some_and(|c| c.is_alphabetic() || c == '_')
        && letters.all(|c| c.is_alphanumeric() || c == '_')
}

/// `text` in two at the last ` in `, ` to ` or ` as `.
fn conversion(text: &str) -> Option<(&str, &str)> {
    let words = [" in ", " to ", " as ", "→", "->"];
    let (at, word) = words.iter().filter_map(|w| Some((text.rfind(w)?, w))).max()?;
    let (from, to) = (text[..at].trim(), text[at + word.len()..].trim());
    (!from.is_empty() && !to.is_empty()).then_some((from, to))
}

impl Session {
    fn run(&self) -> Run<'_> {
        Run {
            session: self,
            until: Instant::now() + self.limit,
            depth: Cell::new(0),
        }
    }

    fn answer(&self, value: Num, style: &Style) -> Answer {
        Answer {
            text: show(&value, style),
            exact: show::is_exact(&value, style),
            value,
            unit: String::new(),
            named: String::new(),
        }
    }

    fn convert(&self, from: &str, to: &str) -> Option<Res<Answer>> {
        let base = match to.to_lowercase().as_str() {
            "bin" | "binary" => 2,
            "oct" | "octal" => 8,
            "dec" | "decimal" => 10,
            "hex" | "hexadecimal" => 16,
            _ => 0,
        };
        let run = self.run();
        let value = |text: &str| run.work_out(text, &Inputs::new());
        if base != 0 {
            let style = Style { base, ..self.style };
            return Some(value(from).map(|value| {
                let mut answer = self.answer(value, &style);
                if base != 10 {
                    answer.text.push_str(&show::small(base.into(), "₀₁₂₃₄₅₆₇₈₉"));
                }
                answer
            }));
        }
        let mut wrong = None;
        for unit in named(to) {
            match units::amount(from, unit, &value) {
                Ok(value) => {
                    let mut answer = self.answer(value, &self.style);
                    unit.symbol().clone_into(&mut answer.unit);
                    return Some(Ok(answer));
                }
                Err(why) => wrong = wrong.or(Some(why)),
            }
        }
        wrong.map(Err)
    }

    /// Work it out without changing anything.
    pub fn preview(&self, text: &str) -> Res<Answer> {
        let text = text.split('@').next().unwrap_or_default();
        let text = text.trim().trim_end_matches('=').trim();
        if text.is_empty() {
            return fail("There is nothing to work out");
        }
        if text.len() > 20_000 {
            return fail("This is too long");
        }
        if let Some((name, rest)) = text.split_once('=') {
            let (name, rest) = (name.trim(), rest.trim());
            if let Some((name, _)) = name.split_once('(') {
                let mut answer = self.answer(0.into(), &self.style);
                answer.text = format!("{} can be used now", name.trim());
                name.trim().clone_into(&mut answer.named);
                self.define(text)?;
                return Ok(answer);
            }
            if !is_name(name) {
                return fail("Only a name can stand before =");
            }
            if name == "ans" || name == "rand" || functions::is_function(name) {
                return Err(format!("{name} already means something"));
            }
            let mut answer = self.preview(rest)?;
            name.clone_into(&mut answer.named);
            return Ok(answer);
        }
        if let Some((from, to)) = conversion(text)
            && let Some(answer) = self.convert(from, to)
        {
            return answer;
        }
        let value = self.run().work_out(text, &Inputs::new())?;
        Ok(self.answer(value, &self.style))
    }

    fn define(&self, text: &str) -> Res<(String, Function)> {
        let (front, rest) = text.split_once('=').ok_or("There is no = in it")?;
        let (name, inputs) = front.split_once('(').ok_or("There is no ( in it")?;
        let inputs = inputs.trim().strip_suffix(')').ok_or("A ) is missing")?;
        let inputs: Vec<String> = inputs.split([';', ',']).map(|i| i.trim().to_owned()).collect();
        let name = name.trim();
        if !is_name(name) || !inputs.iter().all(|i| is_name(i)) {
            return fail("Write a new function like area(w; h) = w × h");
        }
        if functions::is_function(name) {
            return Err(format!("{name} already means something"));
        }
        let function = Function {
            text: rest.trim().to_owned(),
            inputs,
        };
        // A mistake should show now, not when it is used. One is as good a
        // number as any.
        let ones = function
            .inputs
            .iter()
            .map(|i| (i.clone(), Num::from(1)))
            .collect();
        let mut trial = self.clone();
        trial.functions.insert(name.into(), function.clone());
        if let Err(why) = trial.run().work_out(&function.text, &ones)
            && (why.contains("not known") || why.contains("missing") || why.contains("never ends"))
        {
            return Err(why);
        }
        Ok((name.to_owned(), function))
    }

    /// Work it out, and keep the answer and what was given a name.
    pub fn enter(&mut self, text: &str) -> Res<Answer> {
        let answer = self.preview(text)?;
        let plain = text.split('@').next().unwrap_or_default();
        if answer.named.is_empty() {
            self.last = answer.value.clone();
        } else if plain.split('=').next().is_some_and(|front| front.contains('(')) {
            let (name, function) = self.define(plain)?;
            self.functions.insert(name, function);
        } else {
            self.values.insert(answer.named.clone(), answer.value.clone());
            self.last = answer.value.clone();
        }
        Ok(answer)
    }

    pub fn convert_between(&self, text: &str, from: &Unit, to: &Unit) -> Res<Answer> {
        let value = self.run().work_out(text, &Inputs::new())?;
        let mut answer = self.answer(from.convert(&value, to)?, &self.style);
        to.symbol().clone_into(&mut answer.unit);
        Ok(answer)
    }
}

/// The lowest `word` bits, for showing them one by one.
pub fn bits(n: &Num, word: u32) -> Option<Integer> {
    Some(n.whole().ok()? & functions::mask(word))
}
