//! The calculator for Bread OS. The sums are worked out in `breadcalc-engine`.

mod keep;
mod keys;
mod look;
mod rates;

use std::{cell::RefCell, process::ExitCode, rc::Rc, time::Duration};

use breadcalc_engine::{
    Answer, CONSTANTS, FUNCTIONS, Num, Session, Style, UNITS, Unit, above, bits, currencies, factors,
    fraction, named, show,
};
use slint::{ComponentHandle, ModelRc, VecModel};

use keep::{Kept, MOST};

slint::include_modules!();

const USAGE: &str = "Usage: breadcalc [SUM]
       breadcalc --sum SUM

Opens the calculator, with SUM in it if one is given.
With --sum, prints the answer instead.";

/// While typing, a sum that takes long has to wait for Enter.
const TYPING: Duration = Duration::from_millis(60);
/// What goes on with the last answer if nothing is before it.
const GO_ON: &[&str] = &[
    "+", "−", "×", "÷", "^", "%", "!", "²", "³", "⁻¹", " mod ", " and ", " or ", " xor ", "«", "»", "⋙",
];

struct App {
    kept: Kept,
    inverse: bool,
    /// How far back the arrows have gone.
    back: usize,
    /// The day the exchange rates are from.
    day: Option<String>,
    asking: bool,
    /// What the lines of the open list stand for.
    choices: Vec<String>,
    money: usize,
    inputs: Vec<String>,
    shown: Option<Num>,
}

type Shared = Rc<RefCell<App>>;

fn model<T: Clone + 'static>(all: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(all))
}

fn rows(rows: Vec<Vec<Key>>) -> ModelRc<ModelRc<Key>> {
    model(rows.into_iter().map(model).collect())
}

fn money(n: usize) -> (&'static str, &'static str, &'static str) {
    let group = FUNCTIONS
        .iter()
        .find(|(name, _)| *name == "Money")
        .map_or(&[][..], |(_, all)| all);
    group.get(n).copied().unwrap_or_default()
}

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(letters).collect())
}

fn units_of(kind: &str) -> Vec<&'static Unit> {
    UNITS
        .iter()
        .chain(currencies())
        .filter(|u| u.kind == kind)
        .collect()
}

impl App {
    fn answer(&self, sum: &str, limit: Option<Duration>) -> Result<Answer, String> {
        let mut session = self.kept.session.clone();
        if let Some(limit) = limit {
            session.limit = limit;
        }
        if self.kept.mode != 2 {
            session.style.base = 10;
        }
        if self.kept.mode == 4 {
            let [kind, from, to] = &self.kept.units;
            let unit = |name: &str| named(name).into_iter().find(|u| u.kind == kind);
            // A whole conversion can be typed here too.
            if let (Some(from), Some(to)) = (unit(from), unit(to))
                && !sum.contains(" to ")
                && !sum.contains(" in ")
            {
                return session.convert_between(sum, from, to);
            }
        }
        session.preview(sum)
    }

    fn written(answer: &Answer) -> String {
        match answer.unit.as_str() {
            "" => answer.text.clone(),
            unit => format!("{} {unit}", answer.text),
        }
    }

    /// What else there is to say about an answer.
    fn about(&self, answer: &Answer) -> String {
        let mut parts = Vec::new();
        if !answer.named.is_empty() && !answer.text.ends_with("now") {
            parts.push(format!("{} from now on", answer.named));
        }
        if self.kept.mode == 2 {
            let bases = [(2, "bin"), (8, "oct"), (10, "dec"), (16, "hex")];
            for (base, name) in bases {
                let text = show(
                    &answer.value,
                    &Style {
                        base,
                        ..Style::default()
                    },
                );
                if base != self.kept.session.style.base && text.len() <= 24 {
                    parts.push(format!("{name} {text}"));
                }
            }
        } else if answer.unit.is_empty() {
            parts.extend(fraction(&answer.value));
        } else if named(&answer.unit).iter().any(|u| u.kind == "Currency") {
            let day = self.day.as_deref().unwrap_or("an unknown day");
            parts.push(format!("Rates of the ECB and UN, {day}"));
        }
        if !answer.exact && parts.is_empty() && answer.named.is_empty() {
            parts.push("Rounded".into());
        }
        parts.join("  ·  ")
    }
}

/// Put everything that can change on the window.
fn draw(window: &Calculator, app: &App) {
    let (kept, style) = (&app.kept, &app.kept.session.style);
    window.set_mode(kept.mode);
    window.set_inverse(app.inverse);
    window.set_extra(rows(keys::extra(kept.mode, app.inverse)));
    window.set_pad(rows(keys::pad(kept.mode)));
    window.set_base(style.base as i32);
    window.set_word(kept.session.word as i32);
    window.set_angle(keep::angle_number(kept.session.angle));
    window.set_form(keep::form_number(style.form));
    window.set_places(style.places as i32);
    window.set_groups(style.groups);
    window.set_zeroes(style.zeroes);
    let [kind, from, to] = &kept.units;
    window.set_unit_kind(kind.into());
    window.set_unit_from(from.into());
    window.set_unit_to(to.into());
    let (_, usage, title) = money(app.money);
    window.set_money_title(title.into());
    let inputs = usage
        .split("; ")
        .zip(app.inputs.iter().map(String::as_str).chain(std::iter::repeat("")));
    let inputs = inputs.map(|(title, text)| Input {
        title: capital(title).into(),
        text: text.into(),
    });
    window.set_money(model(inputs.collect()));
}

fn draw_past(window: &Calculator, app: &App) {
    let past = app.kept.past.iter().map(|p| Past {
        sum: (&p.sum).into(),
        answer: (&p.answer).into(),
    });
    window.set_past(model(past.collect()));
}

fn draw_bits(window: &Calculator, app: &App) {
    let word = app.kept.session.word;
    let shown = app
        .shown
        .as_ref()
        .filter(|_| app.kept.mode == 2)
        .and_then(|n| bits(n, word));
    let each = shown.map(|n| (0..word).map(|bit| n.get_bit(bit)).collect());
    window.set_bits(model(each.unwrap_or_default()));
}

/// Show the answer to what is typed so far.
fn preview(window: &Calculator, app: &Shared) {
    let sum = window.get_sum();
    window.set_problem("".into());
    let mut app = app.borrow_mut();
    if sum.trim().is_empty() {
        let last = app.kept.past.last().map(|p| (p.answer.clone(), p.value.clone()));
        let (answer, value) = last.unzip();
        window.set_answer(answer.unwrap_or_default().into());
        window.set_about("".into());
        app.shown = value;
    } else {
        match app.answer(&sum, Some(TYPING)) {
            Ok(answer) => {
                window.set_answer(App::written(&answer).into());
                window.set_about(app.about(&answer).into());
                app.shown = Some(answer.value);
            }
            // It is not finished yet, so this is not the time to complain.
            Err(_) => {
                window.set_answer("".into());
                window.set_about("".into());
                app.shown = None;
            }
        }
    }
    draw_bits(window, &app);
}

fn put(window: &Calculator, app: &Shared, text: &str) {
    window.set_sum(text.into());
    window.invoke_type_at(text.len() as i32, text.len() as i32);
    preview(window, app);
}

fn solve(window: &Calculator, app: &Shared) {
    let sum = window.get_sum().trim().to_owned();
    if sum.is_empty() {
        return;
    }
    let said = app.borrow().answer(&sum, None);
    let answer = match said {
        Ok(answer) => answer,
        Err(why) => {
            window.set_answer("".into());
            window.set_problem(why.into());
            if wants_money(&sum) {
                ask_rates(window, app);
            }
            return;
        }
    };
    let (written, about) = {
        let mut app = app.borrow_mut();
        app.back = 0;
        if !answer.named.is_empty() {
            let base = app.kept.session.style.base;
            if app.kept.mode != 2 {
                app.kept.session.style.base = 10;
            }
            let _ = app.kept.session.enter(&sum);
            app.kept.session.style.base = base;
        }
        app.kept.session.last = answer.value.clone();
        let written = App::written(&answer);
        let [_, from, to] = &app.kept.units;
        let sum = match app.kept.mode {
            4 if !sum.contains(" to ") && !sum.contains(" in ") => format!("{sum} {from} to {to}"),
            _ => sum,
        };
        app.kept.past.push(keep::Past {
            sum,
            answer: written.clone(),
            value: answer.value.clone(),
        });
        let extra = app.kept.past.len().saturating_sub(MOST);
        app.kept.past.drain(..extra);
        app.shown = Some(answer.value.clone());
        app.kept.save();
        draw_past(window, &app);
        draw_bits(window, &app);
        (written, app.about(&answer))
    };
    window.set_sum("".into());
    window.set_answer(written.into());
    window.set_about(about.into());
    window.set_problem("".into());
}

/// `10 USD to EUR`, before any rates are known.
fn wants_money(sum: &str) -> bool {
    let last = sum.split_whitespace().last().unwrap_or_default();
    currencies().is_empty()
        && (last.len() == 3 && last.bytes().all(|b| b.is_ascii_alphabetic()) || "€$£¥₹₩".contains(last))
}

fn ask_rates(window: &Calculator, app: &Shared) {
    if app.borrow().asking || !rates::are_old() {
        return;
    }
    app.borrow_mut().asking = true;
    window.set_problem("Loading today's exchange rates".into());
    let window = window.as_weak();
    std::thread::spawn(move || {
        let done = rates::refresh();
        let _ = window.upgrade_in_event_loop(move |window| {
            window.set_problem(done.err().unwrap_or_default().into());
            window.invoke_set("rates".into(), 0);
        });
    });
}

fn press(window: &Calculator, app: &Shared, what: &str) {
    let sum = window.get_sum();
    let (a, b) = (window.get_cursor() as usize, window.get_anchor() as usize);
    let (from, to) = (a.min(b).min(sum.len()), a.max(b).min(sum.len()));
    match what {
        ":clear" => put(window, app, ""),
        ":solve" => solve(window, app),
        ":back" => {
            let from = if from < to {
                from
            } else {
                sum[..from].char_indices().last().map_or(0, |(at, _)| at)
            };
            window.set_sum(format!("{}{}", &sum[..from], &sum[to..]).into());
            window.invoke_type_at(from as i32, from as i32);
            preview(window, app);
        }
        ":inverse" => {
            app.borrow_mut().inverse ^= true;
            draw(window, &app.borrow());
        }
        ":swap" => {
            app.borrow_mut().kept.units.swap(1, 2);
            draw(window, &app.borrow());
            preview(window, app);
        }
        ":copy" => copy(window),
        ":factor" => {
            let said = app
                .borrow()
                .shown
                .clone()
                .ok_or_else(|| "There is no number to factor".into())
                .and_then(|n| {
                    let all = factors(&n)?.into_iter().map(|(p, times)| {
                        if times == 1 {
                            p.to_string()
                        } else {
                            format!("{p}{}", above(times.into()))
                        }
                    });
                    Ok::<_, String>(all.collect::<Vec<_>>().join(" × "))
                });
            match said {
                Ok(text) => window.set_about(text.into()),
                Err(why) => window.set_problem(why.into()),
            }
        }
        // The character before the cursor becomes its code.
        ":char" => match sum[..from].char_indices().last() {
            Some((at, c)) => {
                let style = app.borrow().kept.session.style;
                let code = show(&i64::from(c as u32).into(), &style);
                window.set_sum(format!("{}{code}{}", &sum[..at], &sum[to..]).into());
                window.invoke_type_at((at + code.len()) as i32, (at + code.len()) as i32);
                preview(window, app);
            }
            None => window.set_problem("Type a character first, then press this for its code".into()),
        },
        text => {
            let go_on = sum.is_empty() && GO_ON.contains(&text) && !app.borrow().kept.past.is_empty();
            let text = if go_on {
                format!("ans{text}")
            } else {
                text.to_owned()
            };
            window.set_sum(format!("{}{text}{}", &sum[..from], &sum[to..]).into());
            let at = (from + text.len()) as i32;
            window.invoke_type_at(at, at);
            preview(window, app);
        }
    }
}

fn copy(window: &Calculator) {
    use std::{io::Write, process::Stdio};
    let answer = window.get_answer();
    let mut plain = answer.replace('−', "-");
    if plain.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
        plain = plain.replace(',', "");
    }
    // It stays on the clipboard when the calculator is closed.
    let child = std::process::Command::new("wl-copy")
        .stdin(Stdio::piped())
        .spawn();
    let done = child.and_then(|mut child| {
        child
            .stdin
            .take()
            .map_or(Ok(()), |mut to| to.write_all(plain.as_bytes()))?;
        child.wait()
    });
    match done {
        Ok(status) if status.success() => window.set_about("Copied".into()),
        _ => window.set_problem("It could not be copied. Is wl-clipboard installed?".into()),
    }
}

fn list_lines(app: &App, list: &str) -> Vec<(String, Pick)> {
    let line = |what: &str, title: &str, note: &str, end: &str| {
        let pick = Pick {
            title: title.into(),
            note: note.into(),
            end: end.into(),
        };
        (what.to_owned(), pick)
    };
    let [kind, ..] = &app.kept.units;
    match list {
        "kind" => {
            let mut kinds: Vec<&str> = UNITS.iter().map(|u| u.kind).collect();
            kinds.dedup();
            let mut seen = Vec::new();
            kinds.retain(|k| {
                !seen.contains(k) && {
                    seen.push(*k);
                    true
                }
            });
            kinds.push("Currency");
            kinds.iter().map(|k| line(k, k, "", "")).collect()
        }
        "from" | "to" => units_of(kind)
            .iter()
            .map(|u| line(u.symbol(), &u.title, "", u.symbol()))
            .collect(),
        "money" => (0..10)
            .map(|n| (n, money(n)))
            .map(|(n, (_, usage, title))| line(&n.to_string(), title, usage, ""))
            .collect(),
        _ => {
            let session = &app.kept.session;
            let own = session.functions.iter().map(|(name, f)| {
                line(
                    &format!("{name}("),
                    &format!("{name}({})", f.inputs.join("; ")),
                    &f.text,
                    "Yours",
                )
            });
            let values = session
                .values
                .iter()
                .map(|(name, value)| line(name, name, &show(value, &session.style), "Yours"));
            let functions = FUNCTIONS.iter().flat_map(|(group, all)| {
                all.iter().map(move |(name, usage, does)| {
                    line(&format!("{name}("), &format!("{name}({usage})"), does, group)
                })
            });
            let constants = CONSTANTS.iter().flat_map(|(group, all)| {
                all.iter()
                    .map(move |(name, sign, _)| line(sign, sign, name, group))
            });
            own.chain(values).chain(functions).chain(constants).collect()
        }
    }
}

fn fill_list(window: &Calculator, app: &Shared) {
    let words = window.get_search().to_lowercase();
    let mut app = app.borrow_mut();
    let mut lines = list_lines(&app, &window.get_list());
    lines.retain(|(_, p)| {
        let all = format!("{} {} {}", p.title, p.note, p.end).to_lowercase();
        words.split_whitespace().all(|w| all.contains(w))
    });
    // A name that starts with it comes first.
    lines.sort_by_key(|(_, p)| !p.title.to_lowercase().starts_with(words.trim()));
    let (choices, picks) = lines.into_iter().unzip();
    app.choices = choices;
    window.set_picks(model(picks));
    window.set_picked(0);
}

fn pick(window: &Calculator, app: &Shared, n: i32) {
    let Some(choice) = app.borrow().choices.get(n as usize).cloned() else {
        return;
    };
    let list = window.get_list();
    window.set_list("".into());
    match list.as_str() {
        "names" => press(window, app, &choice),
        "money" => {
            let mut app = app.borrow_mut();
            app.money = choice.parse().unwrap_or(0);
            app.inputs.clear();
            draw(window, &app);
        }
        list => {
            {
                let mut app = app.borrow_mut();
                let units = &mut app.kept.units;
                match list {
                    "from" => units[1] = choice,
                    "to" => units[2] = choice,
                    _ => {
                        let known = units_of(&choice);
                        let symbol =
                            |n: usize| known.get(n).map_or_else(String::new, |u| u.symbol().to_owned());
                        *units = [choice.clone(), symbol(0), symbol(1)];
                        if choice == "Currency" {
                            units[1] = "EUR".into();
                            units[2] = "USD".into();
                        }
                    }
                }
                draw(window, &app);
            }
            preview(window, app);
            window.invoke_begin();
            if app.borrow().kept.units[0] == "Currency" {
                ask_rates(window, app);
            }
        }
    }
}

fn set(window: &Calculator, app: &Shared, name: &str, to: i32) {
    {
        let mut app = app.borrow_mut();
        let session = &mut app.kept.session;
        match name {
            "angle" => session.angle = keep::angle(to),
            "form" => session.style.form = keep::form(to),
            "places" => session.style.places = to.clamp(0, 60) as u32,
            "groups" => session.style.groups = to != 0,
            "zeroes" => session.style.zeroes = to != 0,
            "base" => session.style.base = to as u32,
            "word" => session.word = to as u32,
            "mode" => app.kept.mode = to.clamp(0, 4),
            "rates" => {
                app.asking = false;
                app.day = rates::load().or(app.day.take());
            }
            _ => {}
        }
        draw(window, &app);
    }
    let problem = window.get_problem();
    preview(window, app);
    if name == "rates" {
        window.set_problem(problem);
    }
    if name == "mode" && to == 4 && app.borrow().kept.units[0] == "Currency" {
        ask_rates(window, app);
    }
}

fn connect(window: &Calculator, app: &Shared) {
    macro_rules! on {
        ($set:ident, |$window:ident, $app:ident $(, $arg:ident)*| $body:expr) => {{
            let (weak, app) = (window.as_weak(), app.clone());
            window.$set(move |$($arg),*| {
                let Some($window) = weak.upgrade() else { return };
                let ($window, $app) = (&$window, &app);
                $body
            });
        }};
    }
    on!(on_press, |window, app, what| press(window, app, &what));
    on!(on_changed, |window, app| preview(window, app));
    on!(on_solve, |window, app| solve(window, app));
    on!(on_set, |window, app, name, to| set(window, app, &name, to));
    on!(on_older, |window, app, older| {
        let sum = {
            let mut app = app.borrow_mut();
            let most = app.kept.past.len();
            app.back = if older {
                (app.back + 1).min(most)
            } else {
                app.back.saturating_sub(1)
            };
            let at = most - app.back;
            app.kept.past.get(at).map(|p| p.sum.clone())
        };
        put(window, app, &sum.unwrap_or_default());
    });
    on!(on_reuse, |window, app, n, whole| {
        let line = app.borrow().kept.past.get(n as usize).cloned();
        let Some(line) = line else { return };
        if whole {
            put(window, app, &line.sum);
        } else {
            let answer = line.answer.split(' ').next().unwrap_or_default().to_owned();
            press(window, app, &answer);
        }
    });
    on!(on_flip_bit, |window, app, bit| {
        let flipped = {
            let app = app.borrow();
            let Some(mut n) = app.shown.as_ref().and_then(|n| bits(n, app.kept.session.word)) else {
                return;
            };
            n.toggle_bit(bit as u32);
            show(&n.into(), &app.kept.session.style)
        };
        put(window, app, &flipped);
    });
    on!(on_open_list, |window, app, list| {
        window.set_search("".into());
        window.set_list(list);
        fill_list(window, app);
        window.invoke_begin_list();
    });
    on!(on_filter, |window, app| fill_list(window, app));
    on!(on_pick, |window, app, n| pick(window, app, n));
    on!(on_money_changed, |_window, app, n, text| {
        let mut app = app.borrow_mut();
        let n = n as usize;
        if app.inputs.len() <= n {
            app.inputs.resize(n + 1, String::new());
        }
        app.inputs[n] = text.into();
    });
    on!(on_money_solve, |window, app| {
        let (name, usage, _) = money(app.borrow().money);
        let inputs = app.borrow().inputs.clone();
        let titles: Vec<_> = usage.split("; ").collect();
        let empty = titles
            .iter()
            .enumerate()
            .find(|(n, _)| inputs.get(*n).is_none_or(|i| i.trim().is_empty()));
        if let Some((_, title)) = empty {
            window.set_problem(format!("{} is missing", capital(title)).into());
            return;
        }
        window.set_sum(format!("{name}({})", inputs[..titles.len()].join("; ")).into());
        solve(window, app);
    });
}

fn open(sum: Option<&str>) -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new().select()?;
    slint::set_xdg_app_id("breadcalc")?;
    let window = Calculator::new()?;
    let app = Rc::new(RefCell::new(App {
        kept: Kept::load(),
        inverse: false,
        back: 0,
        day: rates::load(),
        asking: false,
        choices: Vec::new(),
        money: 4,
        inputs: Vec::new(),
        shown: None,
    }));
    connect(&window, &app);
    draw(&window, &app.borrow());
    draw_past(&window, &app.borrow());
    let _look = look::follow(&window);
    put(&window, &app, sum.unwrap_or_default());
    window.run()?;
    app.borrow().kept.save();
    Ok(())
}

/// Let breadd know of a panic, so that the user can report it. The message stays
/// out of it, since it can quote what the user has open.
fn report_panics() {
    use bread_utils::bug::panic::{Config, configure};
    configure(Config {
        app: "calc".into(),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        socket: bread_shared::resolve_socket_path(),
        include_message: false,
    });
}

fn main() -> ExitCode {
    report_panics();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["-V" | "--version"] => println!("breadcalc {}", env!("CARGO_PKG_VERSION")),
        ["-h" | "--help"] => println!("{USAGE}"),
        ["--sum", ref sum @ ..] if !sum.is_empty() => {
            rates::load();
            // Names and settings are those of the window.
            let mut session: Session = Kept::load().session;
            session.style.base = 10;
            match session.preview(&sum.join(" ")) {
                Ok(answer) => println!("{}", App::written(&answer)),
                Err(why) => {
                    eprintln!("{why}");
                    return ExitCode::FAILURE;
                }
            }
        }
        [option, ..] if option.starts_with("--") => {
            eprintln!("{USAGE}");
            return ExitCode::FAILURE;
        }
        ref sum => {
            let sum = sum.join(" ");
            if let Err(why) = open(Some(&sum)) {
                eprintln!("breadcalc: {why}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
