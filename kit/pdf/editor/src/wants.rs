use crate::desk::Desk;
use pdfcraft_engine::FormField;
use pdfcraft_engine::form_scripts::{CalcOp, Calculate, Format, Validate, calculate};
use serde::Deserialize;
use serde_json::{Value, json};

const MOST_DECIMALS: u8 = 6;

#[derive(Deserialize)]
#[serde(tag = "as", rename_all = "camelCase")]
pub enum Wants {
    Anything,
    Number {
        decimals: u8,
        comma: bool,
        unit: String,
        #[serde(default)]
        ahead: bool,
    },
    Percent {
        decimals: u8,
        comma: bool,
    },
    Date {
        pattern: String,
    },
    Time {
        pattern: String,
    },
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Way {
    Sum,
    Product,
    Average,
    Least,
    Most,
}

const WAYS: [(Way, CalcOp, &str); 5] = [
    (Way::Sum, CalcOp::Sum, "sum"),
    (Way::Product, CalcOp::Product, "product"),
    (Way::Average, CalcOp::Average, "average"),
    (Way::Least, CalcOp::Minimum, "least"),
    (Way::Most, CalcOp::Maximum, "most"),
];

#[derive(Deserialize)]
#[serde(tag = "by", rename_all = "camelCase")]
pub enum Works {
    Hand,
    Fields { way: Way, of: Vec<String> },
    Formula { text: String },
}

impl From<Wants> for Format {
    fn from(wants: Wants) -> Self {
        let sep = |comma: bool| if comma { 2 } else { 0 };
        match wants {
            Wants::Anything => Self::None,
            Wants::Number {
                decimals,
                comma,
                unit,
                ahead,
            } => Self::Number {
                decimals: decimals.min(MOST_DECIMALS),
                sep: sep(comma),
                neg: 0,
                currency: match (unit.trim(), ahead) {
                    ("", _) => String::new(),
                    (unit, true) => unit.to_owned(),
                    (unit, false) => format!(" {unit}"),
                },
                prepend: ahead,
            },
            Wants::Percent { decimals, comma } => Self::Percent {
                decimals: decimals.min(MOST_DECIMALS),
                sep: sep(comma),
            },
            Wants::Date { pattern } => Self::Date(pattern),
            Wants::Time { pattern } => Self::Time(pattern),
        }
    }
}

impl Works {
    pub fn read(self, desk: &Desk, own: &str) -> Result<Calculate, String> {
        let known = |name: &str| {
            let fields = &desk.document()?.form;
            let is_known = fields.iter().any(|field| field.name == name) && name != own;
            is_known
                .then_some(())
                .ok_or_else(|| format!("formula: {name}"))
        };
        Ok(match self {
            Self::Hand => Calculate::None,
            Self::Fields { way, of } => {
                of.iter().try_for_each(|name| known(name))?;
                let op = WAYS.iter().find(|(own, ..)| *own as u8 == way as u8);
                let op = op.map_or(CalcOp::Sum, |(_, op, _)| *op);
                Calculate::Simple { op, fields: of }
            }
            Self::Formula { text } => {
                let formula = Calculate::Notation(text);
                formula.reads().iter().try_for_each(|name| known(name))?;
                let is_right = calculate(&formula, &|name| vec![trial(name)]).is_some();
                is_right.then_some(formula).ok_or("formula: ")?
            }
        })
    }
}

fn trial(name: &str) -> String {
    let all = name.bytes().map(u32::from);
    (7 + all.fold(0, |sum, part| (sum * 31 + part) % 9973)).to_string()
}

pub fn limits([min, max]: [Option<f64>; 2]) -> Validate {
    match (min, max) {
        (None, None) => Validate::None,
        _ => Validate::Range { min, max },
    }
}

pub fn works(field: &FormField) -> Value {
    match &field.actions.calculate {
        Calculate::None | Calculate::Custom(_) => Value::Null,
        Calculate::Simple { op, fields } => {
            let way = WAYS.iter().find(|(_, own, _)| own == op);
            let way = way.map(|(.., name)| *name);
            json!({ "by": "fields", "way": way, "of": fields })
        }
        Calculate::Notation(text) => json!({ "by": "formula", "text": text.trim() }),
    }
}
