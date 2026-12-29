//! What money is worth: from the European Central Bank, and for the rest from
//! the United Nations. Only asked for when money is converted, once a day.

use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    process::Command,
    time::{Duration, SystemTime},
};

use breadcalc_engine::{Num, Session, Style, set_rates, show};
use serde_json::{Value, json};

use crate::keep;

const BANK: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml";
const NATIONS: &str = "https://treasury.un.org/operationalrates/xsql2XML.php";
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// Those of the bank come without a name.
const NAMES: &str = "AUD Australian dollar;BGN Bulgarian lev;BRL Brazilian real;CAD Canadian dollar;CHF Swiss franc;CNY Chinese yuan;CZK Czech koruna;DKK Danish krone;EUR Euro;GBP British pound;HKD Hong Kong dollar;HUF Hungarian forint;IDR Indonesian rupiah;ILS Israeli shekel;INR Indian rupee;ISK Icelandic króna;JPY Japanese yen;KRW South Korean won;MXN Mexican peso;MYR Malaysian ringgit;NOK Norwegian krone;NZD New Zealand dollar;PHP Philippine peso;PLN Polish złoty;RON Romanian leu;SEK Swedish krona;SGD Singapore dollar;THB Thai baht;TRY Turkish lira;USD US dollar;ZAR South African rand";

fn path() -> Option<PathBuf> {
    Some(keep::folder("XDG_CACHE_HOME", ".cache")?.join("rates.json"))
}

fn use_rates(all: &Value) -> Option<String> {
    let rates = all["rates"].as_array()?;
    let each = rates
        .iter()
        .filter_map(|r| Some((r[0].as_str()?, r[1].as_str()?, r[2].as_str()?)));
    set_rates(each);
    all["day"].as_str().map(str::to_owned)
}

/// Use the ones from last time. Says which day they are from.
pub fn load() -> Option<String> {
    use_rates(&serde_json::from_slice(&fs::read(path()?).ok()?).ok()?)
}

pub fn are_old() -> bool {
    let changed = path().and_then(|p| fs::metadata(p).ok()?.modified().ok());
    changed.is_none_or(|at| SystemTime::now().duration_since(at).is_ok_and(|age| age > DAY))
}

fn get(address: &str) -> Option<String> {
    let args = [
        "-fsSL",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--max-time",
        "15",
        "--max-filesize",
        "2000000",
    ];
    let said = Command::new("curl").args(args).arg(address).output().ok()?;
    said.status
        .success()
        .then(|| String::from_utf8_lossy(&said.stdout).into_owned())
}

fn between<'a>(text: &'a str, from: &str, to: &str) -> Option<&'a str> {
    let rest = &text[text.find(from)? + from.len()..];
    Some(rest[..rest.find(to)?].trim())
}

fn is_code(code: &str) -> bool {
    code.len() == 3 && code.bytes().all(|b| b.is_ascii_uppercase())
}

type Rates = BTreeMap<String, (String, String)>;

fn read_bank(page: &str) -> Option<(String, Rates)> {
    let day = between(page, "time='", "'").or_else(|| between(page, "time=\"", "\""))?;
    let mut rates = Rates::new();
    for part in page.split("currency=").skip(1) {
        let mut quoted = part.split(['\'', '"']);
        let (code, rate) = (quoted.nth(1)?, quoted.nth(1)?);
        let name = NAMES
            .split(';')
            .find_map(|n| n.strip_prefix(code))
            .unwrap_or(code);
        if is_code(code) {
            rates.insert(code.into(), (name.trim().into(), rate.into()));
        }
    }
    rates.insert("EUR".into(), ("Euro".into(), "1".into()));
    (rates.len() > 1).then(|| (day.to_owned(), rates))
}

/// These are for one dollar, and `dollar` is what a euro is in dollars.
fn read_nations(page: &str, dollar: &str) -> Rates {
    let style = Style {
        places: 12,
        ..Style::default()
    };
    let session = Session::default();
    let dollar = session.preview(dollar).map_or(Num::from(1), |a| a.value);
    let mut rates = Rates::new();
    for part in page.split("<UN_OPERATIONAL_RATES>").skip(1) {
        let field = |name: &str| between(part, &format!("<{name}>"), &format!("</{name}>"));
        let (Some(code), Some(name), Some(rate)) = (field("f_curr_code"), field("name"), field("rate"))
        else {
            continue;
        };
        let worth = session
            .preview(&rate.replace(',', ""))
            .and_then(|a| a.value.mul(&dollar));
        if let (true, Ok(worth)) = (is_code(code), worth) {
            rates.insert(code.into(), (name.into(), show(&worth, &style)));
        }
    }
    rates
}

/// Ask for new ones. Takes a while, so not for the thread of the window.
pub fn refresh() -> Result<(), String> {
    let gone = || "The exchange rates could not be loaded. Check the connection.".to_owned();
    let (day, bank) = get(BANK).as_deref().and_then(read_bank).ok_or_else(gone)?;
    let mut rates = Rates::new();
    if let (Some(page), Some((_, dollar))) = (get(NATIONS), bank.get("USD")) {
        rates = read_nations(&page, dollar);
    }
    // The bank's are from today.
    rates.extend(bank);
    let list: Vec<Value> = rates
        .iter()
        .map(|(code, (name, rate))| json!([code, name, rate]))
        .collect();
    let all = json!({"day": day, "rates": list});
    let path = path().ok_or_else(gone)?;
    keep::write(&path, &all.to_string()).map_err(|e| format!("The exchange rates could not be kept: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_lists_are_read() {
        let page = "<Cube time='2026-12-29'><Cube currency='USD' rate='1.25'/><Cube currency='JPY' rate='160.5'/></Cube>";
        let (day, bank) = read_bank(page).unwrap();
        assert_eq!(day, "2026-12-29");
        assert_eq!(bank["JPY"], ("Japanese yen".into(), "160.5".into()));
        assert_eq!(bank["EUR"].1, "1");
        let page = "<UN_OPERATIONAL_RATES><f_curr_code>AFN</f_curr_code><name>Afghani</name><rate>64</rate></UN_OPERATIONAL_RATES>";
        assert_eq!(read_nations(page, "1.25")["AFN"], ("Afghani".into(), "80".into()));
        assert!(read_bank("nothing").is_none());
    }
}
