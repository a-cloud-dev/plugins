use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::prelude::*;

use crate::change::{self, Change};
use crate::language::refuse;
use crate::paper::{Paper, check_head, check_items};
use crate::tables::Form;
use crate::{pictures, rights};

pub fn locked(id: Id) -> Result<Form> {
    let held: Option<(Id,)> = statement(r#"SELECT "id" FROM "form" WHERE "id" = $1 FOR UPDATE"#)
        .bind(id)
        .one()?;
    if held.is_none() {
        return Err(Error::not_found());
    }
    Form::get(id)
}

#[data]
pub struct Saved {
    pub rev: i64,
}

pub fn save(form: Form) -> Result<Saved> {
    let form = Form {
        rev: form.rev + 1,
        edited_at: Timestamp::now(),
        ..form
    }
    .update()?;
    acloud::live::changed(&form)?;
    Ok(Saved { rev: form.rev })
}

pub fn write(id: Id, change: &Change) -> Result<Saved> {
    rights::to_edit(id)?;
    let mut form = locked(id)?;
    if let Some(head) = &change.head {
        check_head(head)?;
        form.head = Json(head.clone());
        form.title = head.title.trim().to_owned();
    }
    let before = form.paper.0.items.clone();
    let after = change::apply(before.clone(), change);
    check_items(&after)?;
    pictures::check(id, &form.head, &after)?;
    if form.state != "draft" {
        change::retire(&mut form.retired.0, &before, &after);
    }
    form.paper = Json(Paper { items: after });
    save(form)
}

#[data]
pub struct Added {
    pub picture: Id,
}

pub fn add_picture(id: Id, sent: &[Blob]) -> Result<Added> {
    rights::to_edit(id)?;
    let picture = pictures::take(id, sent)?;
    Ok(Added { picture })
}

pub fn set_state(id: Id, state: &str) -> Result<Saved> {
    rights::to_edit(id)?;
    let form = locked(id)?;
    if !["draft", "open", "closed"].contains(&state) || (state == "draft" && form.state != "draft")
    {
        return Err(refuse(
            "A form that was open can only be closed.",
            "Ein Formular, das schon offen war, kannst du nur schließen.",
        ));
    }
    let asks = form.paper.items.iter().any(|item| item.kind.is_asked());
    if state == "open" && !asks {
        return Err(refuse(
            "Add a question first.",
            "Füge zuerst eine Frage hinzu.",
        ));
    }
    save(Form {
        state: state.to_owned(),
        ..form
    })
}
