use crate::desk::Desk;
use serde_json::{Value, json};
use std::sync::Arc;

const SPOT: f64 = 0.5;

#[derive(Clone)]
pub(crate) enum What {
    Order(Value, Option<Arc<Vec<u8>>>),
    Prepare,
}

#[derive(Clone)]
pub(crate) struct Step {
    pub(crate) what: What,
    pub(crate) aim: Option<Value>,
    after: u64,
}

#[derive(Clone, Default)]
pub(crate) struct Base {
    pub(crate) bytes: Arc<Vec<u8>>,
    pub(crate) bookmarks: Value,
}

#[derive(Default)]
pub(crate) struct Steps {
    pub(crate) done: Vec<Step>,
    undone: Vec<Step>,
    pub(crate) base: Base,
    sent: Option<(u64, Base)>,
    torn: Option<u64>,
}

impl Steps {
    pub(crate) fn note(&mut self, what: What, aim: Option<Value>, after: u64) {
        self.done.push(Step { what, aim, after });
        self.undone.clear();
    }

    pub(crate) fn back(&mut self, now: u64) {
        let is_sent = |step: &Step| self.sent.as_ref().is_some_and(|(at, _)| step.after <= *at);
        if self.done.last().is_none_or(is_sent) {
            self.torn = Some(now);
        }
        self.undone.extend(self.done.pop());
    }

    pub(crate) fn forth(&mut self, now: u64) {
        match self.undone.pop() {
            Some(step) => self.done.push(Step { after: now, ..step }),
            None => self.torn = Some(now),
        }
    }

    pub(crate) fn sent(&mut self, at: u64, base: Base) {
        self.sent = Some((at, base));
    }

    pub(crate) fn kept(&mut self, stamp: u64) {
        if let Some((_, base)) = self.sent.take_if(|(at, _)| *at == stamp) {
            self.base = base;
        }
        self.done.retain(|step| step.after > stamp);
        self.undone.clear();
        self.torn = self.torn.filter(|at| *at > stamp);
    }

    pub(crate) fn is_torn(&self) -> bool {
        self.torn.is_some()
    }
}

fn kind_of(order: &Value) -> Option<(&'static str, usize)> {
    let at = |key: &str| Some(order[key].as_u64()? as usize);
    match (order["on"].as_str()?, order["do"].as_str()?) {
        ("comment", _) => Some(("comments", at("index")?)),
        ("content", "text") => Some(("blocks", at("block")?)),
        ("content", "changeLink" | "removeLink") => Some(("links", at("index")?)),
        ("content", _) => Some(("pictures", at("index")?)),
        _ => None,
    }
}

fn number(kind: &str) -> &'static str {
    if kind == "blocks" { "block" } else { "index" }
}

fn sameness(kind: &str, thing: &Value) -> Value {
    match kind {
        "comments" => json!([thing["kind"], thing["author"], thing["text"], thing["name"]]),
        "blocks" => thing["text"].clone(),
        "links" => thing["to"].clone(),
        _ => thing["group"].clone(),
    }
}

fn corner(thing: &Value) -> [f64; 2] {
    let place = match thing["box"].as_array() {
        Some(place) => place.clone(),
        None => thing["boxes"][0].as_array().cloned().unwrap_or_default(),
    };
    [0, 1].map(|at| place.get(at).and_then(Value::as_f64).unwrap_or_default())
}

fn apart(a: &Value, b: &Value) -> f64 {
    let ([a, b], [c, d]) = (corner(a), corner(b));
    (a - c).hypot(b - d)
}

fn is_made_again(thing: &Value, aim: &Value) -> bool {
    let is_like = |key: &str| thing[key] == aim[key];
    is_like("kind") && is_like("author") && is_like("text") && apart(thing, aim) < SPOT
}

impl Desk {
    fn things(&mut self, kind: &str, page: usize) -> Result<Vec<Value>, String> {
        let held = match kind {
            "blocks" | "pictures" => self.content(page)?,
            _ => self.view()?,
        };
        let all = held[kind].as_array().cloned().unwrap_or_default();
        let is_here = |thing: &Value| thing["page"].as_u64().is_none_or(|at| at as usize == page);
        Ok(all.into_iter().filter(is_here).collect())
    }

    fn field(&self, order: &Value) -> Result<Option<Value>, String> {
        if order["on"] != "form" || !order["name"].is_string() {
            return Ok(None);
        }
        let held = self.view()?["fields"].clone();
        let mut fields = held.as_array().into_iter().flatten();
        let field = fields.find(|field| field["name"] == order["name"]);
        Ok(field.map(|field| json!([field["name"], field["value"]])))
    }

    pub(crate) fn aim_of(&mut self, order: &Value) -> Result<Option<Value>, String> {
        if let Some(field) = self.field(order)? {
            return Ok(Some(field));
        }
        let Some(((kind, at), page)) = kind_of(order).zip(order["page"].as_u64()) else {
            return Ok(None);
        };
        let things = self.things(kind, page as usize)?;
        let key = number(kind);
        Ok(things
            .into_iter()
            .find(|thing| thing[key].as_u64() == Some(at as u64)))
    }

    pub(crate) fn aimed(&mut self, order: &mut Value, aim: &Value) -> Result<(), String> {
        if order["on"] == "form" {
            let is_same = self.field(order)?.as_ref() == Some(aim);
            return is_same.then_some(()).ok_or("clash".into());
        }
        let Some(((kind, _), page)) = kind_of(order).zip(order["page"].as_u64()) else {
            return Ok(());
        };
        let wanted = sameness(kind, aim);
        let things = self.things(kind, page as usize)?;
        let same = things
            .iter()
            .filter(|thing| sameness(kind, thing) == wanted);
        let near = same.min_by(|a, b| apart(a, aim).total_cmp(&apart(b, aim)));
        let made_again = || {
            things
                .iter()
                .filter(|_| kind == "comments")
                .find(|thing| is_made_again(thing, aim))
        };
        let key = number(kind);
        order[key] = near.or_else(made_again).ok_or("clash")?[key].clone();
        Ok(())
    }
}
