use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{Clash, Shared};

pub trait Held<S: Shared> {
    fn document(&self) -> S::Doc;
    fn put(&mut self, document: S::Doc, sides: [&S::Doc; 3]);
    fn steps(&self) -> u64;
    fn undo(&mut self) -> bool;
    fn redo(&mut self) -> bool;
}

struct Undone<D> {
    before: D,
    after: D,
}

pub struct Room<S: Shared> {
    agreed: S::Doc,
    sent: Option<S::Doc>,
    saving: Option<S::Doc>,
    filed: S::Doc,
    ends: BTreeMap<u64, S::Doc>,
    last: Option<S::Doc>,
    undone: Vec<Undone<S::Doc>>,
    aparts: Vec<(u64, S::Apart)>,
}

impl<S: Shared> Room<S> {
    pub fn new(agreed: S::Doc) -> Self {
        Self {
            filed: agreed.clone(),
            agreed,
            sent: None,
            saving: None,
            ends: BTreeMap::new(),
            last: None,
            undone: Vec::new(),
            aparts: Vec::new(),
        }
    }

    pub fn hold(&mut self, sent: bool) -> S::Doc {
        let held = self.sent.as_ref().filter(|_| sent).unwrap_or(&self.agreed);
        self.saving = Some(held.clone());
        held.clone()
    }

    pub fn stored(&mut self) {
        self.filed = self.saving.take().unwrap_or_else(|| self.agreed.clone());
    }

    pub fn mine(&mut self, held: &impl Held<S>) -> Result<Value, String> {
        self.sent = None;
        let step = self.ahead(held)?;
        self.sent = (!step.is_null()).then(|| held.document());
        Ok(step)
    }

    pub fn ahead(&self, held: &impl Held<S>) -> Result<Value, String> {
        let base = self.sent.as_ref().unwrap_or(&self.agreed);
        let Some(step) = S::change(base, &held.document())? else {
            return Ok(Value::Null);
        };
        let after = S::changed(base, &step)?;
        Ok(json!({ "step": step, "mark": S::mark(&after).to_string() }))
    }

    pub fn take(&mut self, held: &mut impl Held<S>, change: &Value) -> Result<(), String> {
        if let Some(sent) = self.sent.take().filter(|_| change["own"] == true) {
            self.agreed = sent;
            return Ok(());
        }
        let after = S::changed(&self.agreed, &change["step"])?;
        if change["mark"].as_str() != Some(&S::mark(&after).to_string()) {
            return Err("apart".into());
        }
        if change["own"] == true {
            self.agreed = after;
            return Ok(());
        }
        let base = self.agreed.clone();
        self.join(held, &base, after)
    }

    pub fn base(&self, alone: bool) -> &S::Doc {
        if alone { &self.filed } else { &self.agreed }
    }

    pub fn renew(
        &mut self,
        held: &mut impl Held<S>,
        read: S::Doc,
        alone: bool,
    ) -> Result<(), String> {
        let base = self.base(alone).clone();
        self.filed = read.clone();
        self.join(held, &base, read)
    }

    fn join(
        &mut self,
        held: &mut impl Held<S>,
        base: &S::Doc,
        after: S::Doc,
    ) -> Result<(), String> {
        let now = self.set_apart(held.steps(), (base, &after), held.document())?;
        let merged = S::merge(base, &after, &now).map_err(|Clash(what)| format!("clash {what}"))?;
        self.ends
            .entry(held.steps())
            .or_insert_with(|| self.last.take().unwrap_or_else(|| now.clone()));
        held.put(merged, [base, &after, &now]);
        self.agreed = after;
        Ok(())
    }

    fn set_apart(
        &mut self,
        step: u64,
        (base, after): (&S::Doc, &S::Doc),
        now: S::Doc,
    ) -> Result<S::Doc, String> {
        let Some(apart) = S::apart(base, after, &now) else {
            return Ok(now);
        };
        for one in &mut self.undone {
            one.before = S::moved(&apart, &one.before)?;
            one.after = S::moved(&apart, &one.after)?;
        }
        if let Some(last) = &mut self.last {
            *last = S::moved(&apart, last)?;
        }
        let now = S::moved(&apart, &now)?;
        self.aparts.push((step, apart));
        Ok(now)
    }

    fn as_agreed(&mut self, step: u64, raw: S::Doc) -> S::Doc {
        let mut document = raw;
        for (until, apart) in &mut self.aparts {
            if *until >= step {
                document = S::moved(apart, &document).unwrap_or(document);
                *until = step.saturating_sub(1);
            }
        }
        document
    }

    pub fn wrote(&mut self) {
        self.last = None;
        self.undone.clear();
    }

    pub fn undo(&mut self, held: &mut impl Held<S>) -> bool {
        let (now, step) = (held.document(), held.steps());
        if !held.undo() {
            return false;
        }
        let raw = held.document();
        let before = self.as_agreed(step, raw.clone());
        let end = self.ends.remove(&step).or_else(|| self.last.take());
        let end = end.unwrap_or_else(|| now.clone());
        let after = S::merge(&end, &before, &now).unwrap_or_else(|_| now.clone());
        held.put(after, [&end, &now, &raw]);
        self.last = Some(before.clone());
        self.undone.push(Undone { before, after: end });
        true
    }

    pub fn redo(&mut self, held: &mut impl Held<S>) -> bool {
        let now = held.document();
        if !held.redo() {
            return false;
        }
        let raw = held.document();
        if let Some(Undone { before, after }) = self.undone.pop() {
            let merged = S::merge(&before, &after, &now).unwrap_or_else(|_| now.clone());
            held.put(merged, [&before, &now, &raw]);
        }
        self.last = None;
        true
    }
}

pub const LIVE: &str = "room.";

pub fn asked<S: Shared, H: Held<S>>(
    room: &mut Option<Room<S>>,
    held: &mut H,
    id: &str,
    params: &Value,
) -> Option<Result<Value, String>> {
    if id == "room.start" {
        *room = Some(Room::new(held.document()));
        return Some(Ok(Value::Null));
    }
    if id == "room.end" {
        *room = None;
        return Some(Ok(Value::Null));
    }
    let Some(room) = room else {
        return id.starts_with(LIVE).then(|| Err("no room is open".into()));
    };
    Some(match id {
        "room.mine" => room.mine(held),
        "room.ahead" => room.ahead(held),
        "room.stored" => {
            room.stored();
            Ok(Value::Null)
        }
        "room.take" => room.take(held, params).map(|()| Value::Null),
        "edit.undo" => Ok(json!(room.undo(held))),
        "edit.redo" => Ok(json!(room.redo(held))),
        _ => return None,
    })
}
