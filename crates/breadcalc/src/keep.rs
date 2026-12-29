//! What is still there the next time: settings, names, functions and what was
//! worked out.

use std::{env, fs, io, path::PathBuf};

use breadcalc_engine::{Angle, Form, Function, Num, Session};
use serde_json::{Value, json};

/// As many lines are kept as anybody would look back at.
pub const MOST: usize = 300;

#[derive(Debug, Clone, PartialEq)]
pub struct Past {
    pub sum: String,
    pub answer: String,
    pub value: Num,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Kept {
    pub session: Session,
    pub mode: i32,
    pub past: Vec<Past>,
    /// The kind of unit, and the two units.
    pub units: [String; 3],
}

impl Default for Kept {
    fn default() -> Self {
        Self {
            session: Session::default(),
            mode: 0,
            past: Vec::new(),
            units: ["Length", "m", "ft"].map(str::to_owned),
        }
    }
}

/// `$name/breadcalc`, or the same under the home folder.
pub fn folder(name: &str, home: &str) -> Option<PathBuf> {
    let absolute = |name| env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let base = absolute(name).or_else(|| Some(absolute("HOME")?.join(home)))?;
    Some(base.join("breadcalc"))
}

/// Replaces the file in one step, so a crash leaves the old or the new one.
pub fn write(path: &PathBuf, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = path.with_extension(format!("{}.new", std::process::id()));
    fs::write(&new, text)?;
    fs::rename(&new, path)
}

const FORMS: [Form; 4] = [Form::Auto, Form::Fixed, Form::Scientific, Form::Engineering];
const ANGLES: [Angle; 3] = [Angle::Degrees, Angle::Radians, Angle::Gradians];

pub fn form(n: i32) -> Form {
    FORMS.get(n as usize).copied().unwrap_or_default()
}

pub fn form_number(form: Form) -> i32 {
    FORMS.iter().position(|f| *f == form).unwrap_or(0) as i32
}

pub fn angle(n: i32) -> Angle {
    ANGLES.get(n as usize).copied().unwrap_or_default()
}

pub fn angle_number(angle: Angle) -> i32 {
    ANGLES.iter().position(|a| *a == angle).unwrap_or(0) as i32
}

impl Kept {
    pub fn to_json(&self) -> Value {
        let s = &self.session;
        let values: serde_json::Map<_, _> = s
            .values
            .iter()
            .map(|(n, v)| (n.clone(), v.save().into()))
            .collect();
        let functions = s.functions.iter().map(|(n, f)| json!([n, f.inputs, f.text]));
        let past = self.past.iter().map(|p| json!([p.sum, p.answer, p.value.save()]));
        json!({
            "mode": self.mode,
            "angle": angle_number(s.angle),
            "form": form_number(s.style.form),
            "places": s.style.places,
            "groups": s.style.groups,
            "zeroes": s.style.zeroes,
            "base": s.style.base,
            "word": s.word,
            "last": s.last.save(),
            "values": values,
            "functions": functions.collect::<Vec<_>>(),
            "past": past.collect::<Vec<_>>(),
            "units": self.units,
        })
    }

    /// Leaves out whatever cannot be read.
    pub fn from_json(all: &Value) -> Self {
        let mut kept = Self::default();
        let number = |name: &str| all[name].as_i64().and_then(|n| i32::try_from(n).ok());
        let text = |value: &Value| value.as_str().map(str::to_owned);
        let s = &mut kept.session;
        kept.mode = number("mode").filter(|n| (0..5).contains(n)).unwrap_or(0);
        s.angle = angle(number("angle").unwrap_or(0));
        s.style.form = form(number("form").unwrap_or(0));
        if let Some(places) = number("places").filter(|n| (0..=60).contains(n)) {
            s.style.places = places as u32;
        }
        s.style.groups = all["groups"] == true;
        s.style.zeroes = all["zeroes"] == true;
        if let Some(base) = number("base").filter(|n| [2, 8, 10, 16].contains(n)) {
            s.style.base = base as u32;
        }
        if let Some(word) = number("word").filter(|n| [8, 16, 32, 64].contains(n)) {
            s.word = word as u32;
        }
        if let Some(last) = all["last"].as_str().and_then(Num::load) {
            s.last = last;
        }
        for (name, value) in all["values"].as_object().into_iter().flatten() {
            if let Some(value) = value.as_str().and_then(Num::load) {
                s.values.insert(name.clone(), value);
            }
        }
        for function in all["functions"].as_array().into_iter().flatten() {
            let inputs = function[1]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(text)
                .collect();
            if let (Some(name), Some(text)) = (text(&function[0]), text(&function[2])) {
                s.functions.insert(name, Function { inputs, text });
            }
        }
        for line in all["past"].as_array().into_iter().flatten() {
            if let (Some(sum), Some(answer), Some(value)) = (
                text(&line[0]),
                text(&line[1]),
                line[2].as_str().and_then(Num::load),
            ) {
                kept.past.push(Past { sum, answer, value });
            }
        }
        for (n, unit) in kept.units.iter_mut().enumerate() {
            if let Some(saved) = text(&all["units"][n]) {
                *unit = saved;
            }
        }
        kept
    }

    pub fn load() -> Self {
        let read = || {
            let path = folder("XDG_STATE_HOME", ".local/state")?.join("state.json");
            serde_json::from_slice::<Value>(&fs::read(path).ok()?).ok()
        };
        read().map_or_else(Self::default, |all| Self::from_json(&all))
    }

    pub fn save(&self) {
        let Some(folder) = folder("XDG_STATE_HOME", ".local/state") else {
            return;
        };
        if let Err(why) = write(&folder.join("state.json"), &self.to_json().to_string()) {
            eprintln!("breadcalc: what you worked out was not kept: {why}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_comes_back() {
        let mut kept = Kept::default();
        kept.session.enter("vat = 1/3").unwrap();
        kept.session.enter("tax(x; y) = x × vat + y").unwrap();
        let answer = kept.session.enter("√2").unwrap();
        kept.session.style.base = 16;
        kept.session.style.groups = true;
        kept.mode = 2;
        kept.past.push(Past {
            sum: "√2".into(),
            answer: answer.text,
            value: answer.value,
        });
        assert_eq!(Kept::from_json(&kept.to_json()), kept);
    }

    #[test]
    fn nonsense_is_left_out() {
        let odd = json!({"mode": 9, "base": 7, "word": "x", "places": -1, "past": [1, ["a"]], "functions": {}, "units": 3});
        assert_eq!(Kept::from_json(&odd), Kept::default());
    }
}
