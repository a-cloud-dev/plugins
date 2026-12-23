use gridcraft_engine::core::{CellRef, Value};
use gridcraft_engine::display;
use gridcraft_engine::model::{Sheet, Workbook};
use gridcraft_engine::numfmt::{NumberFormat, format_value_full};

use super::{Language, Way, dates, error_at, formula};

pub struct Shown {
    pub text: String,
    pub colour: Option<[u8; 3]>,
    pub numeric: bool,
    pub fill: Option<(char, usize)>,
}

impl Language {
    pub fn shown(self, value: &Value, code: &str, wb: &Workbook) -> Shown {
        let german = self == Self::German;
        let localised = if german { dates::localised(code) } else { None };
        let date = localised.is_some();
        let formatted = display::format(value, localised.as_deref().unwrap_or(code), wb);
        let text = match value {
            Value::Number(_) if german && !date => separators(&formatted.text),
            Value::Number(_) if date => dates::names(&formatted.text),
            Value::Bool(_) | Value::Error(_) if german => constant(&formatted.text),
            _ => formatted.text,
        };
        Shown {
            text,
            colour: formatted.color.and_then(|colour| colour.rgb()),
            numeric: formatted.numeric,
            fill: formatted.fill,
        }
    }

    pub fn field(self, text: &str) -> String {
        let trimmed = text.trim();
        let signed = text.starts_with(['+', '-', '@', '\'']);
        let known = self == Self::German
            && (!signed || number(trimmed).is_some() || dates::typed(trimmed).is_some());
        if known { typed(text) } else { text.to_string() }
    }

    pub fn exported(self, workbook: &Workbook, sheet: &Sheet, at: CellRef) -> String {
        let value = sheet.value(at);
        let code = workbook.styles.get(sheet.style_id(at)).num_fmt.as_str();
        match value {
            Value::Number(_) if dates::localised(code).is_none() => {
                self.general(display::value_text(workbook, sheet, at))
            }
            _ if self == Self::English => display::value_text(workbook, sheet, at),
            _ => self.shown(&value, code, workbook).text,
        }
    }

    pub fn stored(self, workbook: &Workbook, sheet: &Sheet, at: CellRef) -> String {
        let value = sheet.value(at);
        let code = workbook.styles.get(sheet.style_id(at)).num_fmt.as_str();
        let whole = matches!(value, Value::Number(_))
            && !code.contains('%')
            && dates::localised(code).is_none();
        if whole {
            let plain = NumberFormat::parse("General");
            return self.general(format_value_full(&value, &plain, workbook.date_system).text);
        }
        self.exported(workbook, sheet, at)
    }

    pub fn general(self, text: String) -> String {
        match self {
            Self::English => text,
            Self::German => separators(&text),
        }
    }
}

fn constant(text: &str) -> String {
    match text {
        "TRUE" => "WAHR".into(),
        "FALSE" => "FALSCH".into(),
        _ => error_at(text, Way::Out).map_or_else(|| text.to_string(), |(_, shown)| shown.into()),
    }
}

fn separators(text: &str) -> String {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let mut before = None;
    let mut chars = text.chars().peekable();
    let mut out = String::with_capacity(text.len());
    while let Some(c) = chars.next() {
        let between = digit(before) || digit(chars.peek().copied());
        out.push(match c {
            ',' if between => '.',
            '.' if between => ',',
            _ => c,
        });
        before = Some(c);
    }
    out
}

fn split_number(text: &str) -> (&str, &str, &str) {
    let start = text.find(|c| !matches!(c, '+' | '-' | '(')).unwrap_or(0);
    let end = text
        .rfind(|c: char| c.is_ascii_digit() || c == ',')
        .map_or(start, |at| at + 1);
    (
        &text[..start],
        &text[start..end.max(start)],
        &text[end.max(start)..],
    )
}

fn number(text: &str) -> Option<String> {
    let (sign, body, tail) = split_number(text);
    if !matches!(tail.trim(), "" | "%" | ")") {
        return None;
    }
    let (mantissa, power) = body.split_once(['e', 'E']).unwrap_or((body, ""));
    if !power.is_empty() && power.trim_start_matches(['+', '-']).parse::<u16>().is_err() {
        return None;
    }
    let (whole, part) = mantissa.split_once(',').unwrap_or((mantissa, ""));
    let digits = |text: &str| text.chars().all(|c| c.is_ascii_digit());
    let mut groups = whole.split('.');
    let first = groups.next().unwrap_or_default();
    let grouped = whole.contains('.');
    let fits = digits(first)
        && digits(part)
        && (!grouped || (1..=3).contains(&first.len()))
        && groups.all(|group| group.len() == 3 && digits(group));
    if !fits || first.is_empty() && part.is_empty() {
        return None;
    }
    let whole = whole.replace('.', ",");
    let point = if part.is_empty() { "" } else { "." };
    let power = body.get(mantissa.len()..).unwrap_or_default();
    Some(format!("{sign}{whole}{point}{part}{power}{}", tail.trim()))
}

pub(super) fn typed(text: &str) -> String {
    let trimmed = text.trim();
    if text.starts_with('\'') {
        return text.to_string();
    }
    if text.starts_with('=') {
        return formula::translate(text, Way::In);
    }
    if let Some(found) = number(trimmed).or_else(|| dates::typed(trimmed)) {
        return found;
    }
    if text.starts_with(['+', '-', '@']) {
        return formula::translate(text, Way::In);
    }
    match trimmed.to_uppercase().as_str() {
        "WAHR" => "TRUE".into(),
        "FALSCH" => "FALSE".into(),
        upper => error_at(upper, Way::In)
            .filter(|(length, _)| *length == upper.len())
            .map_or_else(|| text.to_string(), |(_, english)| english.into()),
    }
}

pub(super) fn edited(text: &str) -> String {
    if text.starts_with('=') {
        return formula::translate(text, Way::Out);
    }
    if let Some(found) = dates::edited(text) {
        return found;
    }
    let plain = text.trim_end_matches('%').replace(',', "");
    if plain.parse::<f64>().is_ok() {
        return separators(text);
    }
    constant(text)
}

pub(super) fn known_currency(text: &str) -> Option<&str> {
    let inner = text.trim();
    inner
        .strip_suffix('€')
        .or_else(|| inner.strip_prefix('€'))
        .map(str::trim)
}

impl Language {
    pub fn currency(self, typed: &str) -> Option<(String, &'static str)> {
        let inner = known_currency(typed)?;
        let plain = match self {
            Self::German => number(inner)?,
            Self::English => inner.to_string(),
        };
        plain.replace(',', "").parse::<f64>().ok()?;
        let whole = !plain.contains('.');
        let code = match (self, whole) {
            (Self::German, true) => "#,##0 \"€\"",
            (Self::German, false) => "#,##0.00 \"€\"",
            (Self::English, true) => "\"€\"#,##0",
            (Self::English, false) => "\"€\"#,##0.00",
        };
        Some((plain, code))
    }
}
