use pdfcraft_engine::FormField;
use pdfcraft_engine::form_scripts::{Format, Validate};
use serde_json::{Value, json};

const SPECIAL: [&str; 4] = ["99999", "99999-9999", "(999) 999-9999", "999-99-9999"];

pub fn reads(field: &FormField) -> Option<String> {
    let [value] = field.value.as_slice() else {
        return None;
    };
    let shown = field.actions.format_value(value);
    (shown != *value).then_some(shown)
}

pub fn rule(field: &FormField) -> Value {
    let (kind, pattern, comma) = match &field.actions.format {
        Format::None => ("free", None, false),
        Format::Number { sep, .. } => ("number", None, matches!(sep, 2 | 3)),
        Format::Percent { sep, .. } => ("percent", None, matches!(sep, 2 | 3)),
        Format::Date(pattern) => ("date", Some(pattern.as_str()), false),
        Format::Time(pattern) => ("time", Some(pattern.as_str()), false),
        Format::Mask(pattern) => ("mask", Some(pattern.as_str()), false),
        Format::Special(at) => ("mask", SPECIAL.get(usize::from(*at)).copied(), false),
    };
    let (least, most) = match field.actions.validate {
        Validate::Range { min, max } => (min, max),
        Validate::None => (None, None),
    };
    if kind == "free" && least.is_none() && most.is_none() {
        return Value::Null;
    }
    let (decimals, unit, ahead) = match &field.actions.format {
        Format::Number {
            decimals,
            currency,
            prepend,
            ..
        } => (*decimals, currency.trim(), *prepend),
        Format::Percent { decimals, .. } => (*decimals, "", false),
        _ => (0, "", false),
    };
    json!({ "decimals": decimals, "unit": unit, "ahead": ahead, "kind": kind, "pattern": pattern, "comma": comma, "least": least, "most": most })
}
