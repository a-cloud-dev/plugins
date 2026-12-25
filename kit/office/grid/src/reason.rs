use gridcraft_engine::calc::is_known_function;
use gridcraft_engine::calc::recalc::evaluate_inner_expr;
use gridcraft_engine::core::{CellError, CellRef, RangeRef, Value};
use gridcraft_engine::display::formula_hidden;
use gridcraft_engine::formula::{BinOp, Expr, RefKind, Reference, print, quote_sheet};
use gridcraft_engine::model::{Sheet, Workbook};
use serde_json::{Value as Json, json};

use crate::editor::Editor;
use crate::language::Language;

pub(crate) const WHY: &str = "surface.why";

const DEEPEST: usize = 64;
const LOOKUPS: &[&str] = &["VLOOKUP", "HLOOKUP", "XLOOKUP", "LOOKUP", "MATCH", "XMATCH"];
const NUMBERS_ONLY: &[&str] = &["VALUE", "NUMBERVALUE", "DATEVALUE", "TIMEVALUE"];
const CHOOSING: &[&str] = &["LET", "LAMBDA", "IFS", "SWITCH", "CHOOSE"];

struct Spot<'a> {
    wb: &'a Workbook,
    sheet: usize,
    at: CellRef,
    language: Language,
    seen_from: usize,
}

fn single(reference: &Reference) -> Option<CellRef> {
    match &reference.kind {
        RefKind::Cell(anchor) => Some(anchor.cell()),
        _ => None,
    }
}

fn bare(mut part: &Expr) -> &Expr {
    while let Expr::Paren(inner) = part {
        part = inner;
    }
    part
}

impl Spot<'_> {
    fn value(&self, part: &Expr) -> Value {
        evaluate_inner_expr(self.wb, self.sheet, self.at, part)
    }

    fn fails(&self, part: &Expr, error: CellError) -> bool {
        let area = matches!(part, Expr::Ref(reference) if single(reference).is_none());
        !area && self.value(part).as_error() == Some(error)
    }

    fn as_number(&self, part: &Expr) -> Value {
        let zero = Box::new(Expr::Number(0.0));
        self.value(&Expr::Binary(BinOp::Add, Box::new(part.clone()), zero))
    }

    fn sheet_of(&self, reference: &Reference) -> Option<usize> {
        match reference.sheet_name() {
            Some(name) => self.wb.sheet_index(name),
            None => Some(self.sheet),
        }
    }

    fn label(&self, sheet: usize, area: RangeRef) -> String {
        let place = if area.start == area.end {
            area.start.a1()
        } else {
            area.a1()
        };
        match self.wb.sheet(sheet) {
            Some(held) if sheet != self.seen_from => {
                format!("{}!{place}", quote_sheet(&held.name))
            }
            _ => place,
        }
    }

    fn place(&self, part: &Expr) -> Option<String> {
        let Expr::Ref(reference) = bare(part) else {
            return None;
        };
        Some(self.label(self.sheet_of(reference)?, reference.range()))
    }

    fn written(&self, part: &Expr) -> String {
        self.language.formula_out(&print(part))
    }

    fn told(&self, value: &Value) -> String {
        self.language.shown(value, "General", self.wb).text
    }

    fn next<'e>(&self, part: &'e Expr, error: CellError) -> Option<&'e Expr> {
        let first = |parts: Vec<&'e Expr>| parts.into_iter().find(|part| self.fails(part, error));
        match part {
            Expr::Paren(inner) | Expr::Unary(_, inner) => first(vec![inner]),
            Expr::Binary(_, left, right) => first(vec![left, right]),
            Expr::Call(name, _) if CHOOSING.contains(&name.as_str()) => None,
            Expr::Call(name, parts) if name == "IF" => {
                let asked = parts.first()?;
                if self.fails(asked, error) {
                    return Some(asked);
                }
                let holds = matches!(self.as_number(asked), Value::Number(number) if number != 0.0);
                first(parts.get(if holds { 1 } else { 2 }).into_iter().collect())
            }
            Expr::Call(name, parts) if name == "IFERROR" || name == "IFNA" => {
                first(parts.iter().rev().collect())
            }
            Expr::Call(_, parts) => first(parts.iter().collect()),
            _ => None,
        }
    }

    fn culprit<'e>(&self, whole: &'e Expr, error: CellError) -> &'e Expr {
        let mut part = whole;
        for _ in 0..DEEPEST {
            match self.next(part, error) {
                Some(inner) => part = inner,
                None => break,
            }
        }
        part
    }

    fn text_among<'e>(&self, mut parts: impl Iterator<Item = &'e Expr>) -> Option<Json> {
        parts.find_map(|part| {
            let Value::Text(text) = self.value(part) else {
                return None;
            };
            self.as_number(part).as_error()?;
            Some(json!({ "kind": "text", "at": self.place(part), "text": &*text }))
        })
    }

    fn zero(&self, part: &Expr) -> Json {
        let empty = self.value(part) == Value::Empty;
        json!({ "kind": "zero", "at": self.place(part), "empty": empty, "part": self.written(bare(part)) })
    }

    fn near(&self, wanted: &Value, sheet: usize, area: RangeRef) -> Option<Json> {
        let found = self
            .wb
            .sheet(sheet)?
            .cells
            .iter_range(area)
            .find_map(|(at, cell)| {
                let how = match (wanted, &cell.value) {
                    (Value::Number(number), Value::Text(text)) => {
                        let read = self.language.typed(text.trim());
                        (read.parse() == Ok(*number)).then_some("text")
                    }
                    (Value::Text(text), Value::Number(number)) => {
                        let read = self.language.typed(text.trim());
                        (read.parse() == Ok(*number)).then_some("number")
                    }
                    (Value::Text(one), Value::Text(other)) => {
                        let same = one.trim().to_lowercase() == other.trim().to_lowercase();
                        same.then_some("spaces")
                    }
                    _ => None,
                };
                how.map(|how| (at, how))
            });
        found.map(|(at, how)| json!({ "at": self.label(sheet, RangeRef::cell(at)), "how": how }))
    }

    fn not_found(&self, name: &str, parts: &[Expr]) -> Option<Json> {
        let (wanted, list) = (self.value(parts.first()?), parts.get(1)?);
        if let Value::Error(_) | Value::Array(_) = wanted {
            return None;
        }
        let Expr::Ref(reference) = bare(list) else {
            return Some(
                json!({ "kind": "missing", "what": self.told(&wanted), "from": self.place(&parts[0]) }),
            );
        };
        let sheet = self.sheet_of(reference)?;
        let mut area = reference.range();
        match name {
            "VLOOKUP" => area.end.col = area.start.col,
            "HLOOKUP" => area.end.row = area.start.row,
            _ => {}
        }
        Some(json!({
            "kind": "missing",
            "what": self.told(&wanted),
            "from": self.place(parts.first()?),
            "in": self.label(sheet, area),
            "near": self.near(&wanted, sheet, area),
        }))
    }

    fn of_call(&self, name: &str, parts: &[Expr], error: CellError) -> Option<Json> {
        match error {
            CellError::Name if !is_known_function(name) => {
                let close = self.language.closest(name);
                Some(json!({ "kind": "function", "name": name, "close": close }))
            }
            CellError::NA if LOOKUPS.contains(&name) => self.not_found(name, parts),
            CellError::Div0 if name.starts_with("AVERAGE") => {
                Some(json!({ "kind": "numberless", "at": self.place(parts.first()?) }))
            }
            CellError::Div0 if name == "MOD" || name == "QUOTIENT" => {
                Some(self.zero(parts.get(1)?))
            }
            CellError::Value if name == "FIND" || name == "SEARCH" => {
                let what = self.told(&self.value(parts.first()?));
                Some(json!({ "kind": "missing", "what": what, "in": self.place(parts.get(1)?) }))
            }
            CellError::Value if NUMBERS_ONLY.contains(&name) => self.text_among(parts.iter()),
            CellError::Ref if name == "VLOOKUP" || name == "HLOOKUP" => {
                let Expr::Ref(reference) = bare(parts.get(1)?) else {
                    return None;
                };
                let area = reference.range();
                let has = if name == "VLOOKUP" {
                    area.end.col - area.start.col
                } else {
                    area.end.row - area.start.row
                };
                let wanted = self.told(&self.value(parts.get(2)?));
                Some(
                    json!({ "kind": "narrow", "at": self.place(&parts[1]), "has": has + 1, "wanted": wanted, "rows": name == "HLOOKUP" }),
                )
            }
            _ => None,
        }
    }

    fn why(&self, part: &Expr, error: CellError) -> Json {
        let known = match (part, error) {
            (Expr::Error(CellError::Ref), _) => Some(json!({ "kind": "gone" })),
            (Expr::Name(name), CellError::Name) => Some(json!({ "kind": "name", "name": name })),
            (Expr::Binary(BinOp::Div, _, below), CellError::Div0) => Some(self.zero(below)),
            (Expr::Binary(_, left, right), CellError::Value) => {
                self.text_among([&**left, &**right].into_iter())
            }
            (Expr::Unary(_, inner), CellError::Value) => self.text_among(std::iter::once(&**inner)),
            (Expr::Call(name, parts), _) => self.of_call(name, parts, error),
            _ => None,
        };
        known.unwrap_or_else(|| {
            let function = match part {
                Expr::Call(name, _) => Some(self.language.function(name)),
                _ => None,
            };
            json!({ "kind": "other", "function": function })
        })
    }
}

fn anchor(sheet: &Sheet, at: CellRef) -> CellRef {
    let own = sheet.cell(at).is_some_and(|cell| cell.formula.is_some());
    if own {
        return at;
    }
    sheet.spill_anchor(at).unwrap_or(at)
}

impl Editor {
    pub(crate) fn why(&mut self) -> Result<Json, String> {
        let traced = self.session.run("formulas.traceError", Json::Null)?;
        let document = self.document()?;
        let (wb, seen_from) = (&document.wb, document.sheet_index());
        let source = &traced["source"];
        let sheet = source["sheet"]
            .as_str()
            .and_then(|name| wb.sheet_index(name));
        let at = source["cell"].as_str().and_then(CellRef::parse);
        let (Some(sheet), Some(at)) = (sheet, at) else {
            return Ok(Json::Null);
        };
        let held = wb.sheet(sheet).ok_or("no such sheet")?;
        if formula_hidden(wb, held, at) {
            return Ok(Json::Null);
        }
        let Some(error) = held.value(at).as_error() else {
            return Ok(Json::Null);
        };
        let spot = Spot {
            wb,
            sheet,
            at,
            language: self.language,
            seen_from,
        };
        let formula = held
            .cell(anchor(held, at))
            .and_then(|cell| cell.formula.as_ref());
        let why = formula
            .and_then(|formula| {
                formula.with_expr(|whole| spot.why(spot.culprit(whole, error), error))
            })
            .unwrap_or_else(|| json!({ "kind": "typed" }));
        let here = sheet == seen_from && at == document.selection.active;
        Ok(json!({
            "error": self.language.formula_out(error.as_str()),
            "at": (!here).then(|| spot.label(sheet, RangeRef::cell(at))),
            "why": why,
        }))
    }
}
