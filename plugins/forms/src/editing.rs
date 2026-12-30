use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::prelude::*;

use crate::change::{self, Change};
use crate::language::refuse;
use crate::paper::{Item, Kind, Paper, Rules, check_head, check_items};
use crate::tables::Form;
use crate::{finding, pictures, rights, sending};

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

pub fn answers_changed(form: Id) -> Result<()> {
    statement(r#"UPDATE "form" SET "news" = "news" + 1 WHERE "id" = $1"#)
        .bind(form)
        .execute()?;
    acloud::live::changed(Subject::new("results", form))
}

fn is_same_sort(one: Kind, other: Kind) -> bool {
    let sort = |kind| match kind {
        Kind::One | Kind::Many | Kind::Drop => Kind::One,
        Kind::Short | Kind::Long => Kind::Short,
        Kind::Scale | Kind::Stars => Kind::Scale,
        kind => kind,
    };
    sort(one) == sort(other)
}

fn check_kinds(form: Id, before: &[Item], after: &[Item]) -> Result<()> {
    let is_turned = |old: &Item| {
        let mut after = after.iter();
        after.any(|new| new.id == old.id && !is_same_sort(old.kind, new.kind))
    };
    if !before.iter().any(is_turned) || sending::count(form)? == 0 {
        return Ok(());
    }
    Err(refuse(
        "This question has answers. Add a new question for another kind.",
        "Zu dieser Frage gibt es Antworten. Füge für eine andere Art eine neue Frage hinzu.",
    ))
}

pub fn save(form: Form) -> Result<Saved> {
    let form = Form {
        rev: form.rev + 1,
        edited_at: Timestamp::now(),
        ..form
    }
    .update()?;
    acloud::live::changed(&form)?;
    finding::write(&form)?;
    Ok(Saved { rev: form.rev })
}

pub fn write(id: Id, change: &Change) -> Result<Saved> {
    rights::to_edit(id)?;
    let mut form = locked(id)?;
    if let Some(part) = &change.head {
        let head = change::merged(&form.head, part)?;
        check_head(&head)?;
        head.title.trim().clone_into(&mut form.title);
        form.head = Json(head);
    }
    let before = form.paper.0.items.clone();
    let after = change::apply(before.clone(), change);
    check_items(&after)?;
    pictures::check(id, &form.head, &after)?;
    if form.state != "draft" {
        check_kinds(id, &before, &after)?;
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

pub fn take_picture(id: Id, file: &str) -> Result<Added> {
    rights::to_edit(id)?;
    let picture = pictures::take(id, &[pictures::from_files(file)?])?;
    Ok(Added { picture })
}

const MOST_TITLE: usize = 80;

pub fn set_state(id: Id, state: &str) -> Result<()> {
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
    let barren = form.paper.items.iter().find(|item| !item.has_choice());
    if let Some(item) = barren.filter(|_| state == "open") {
        if item.title.trim().is_empty() {
            return Err(refuse(
                "A question without words has no choices yet. Fill it in or delete it.",
                "Eine Frage ohne Text hat noch keine Auswahl. Fülle sie aus oder lösche sie.",
            ));
        }
        let title: String = item.title.chars().take(MOST_TITLE).collect();
        return Err(refuse(
            &format!("The question “{title}” has no choices yet. Add some first."),
            &format!("Die Frage „{title}“ hat noch keine Auswahl. Füge zuerst welche hinzu."),
        ));
    }
    save(Form {
        state: state.to_owned(),
        ..form
    })?;
    Ok(())
}

const MOST_WORDS: usize = 2000;

pub fn set_rules(id: Id, rules: Rules) -> Result<()> {
    rights::to_edit(id)?;
    let form = locked(id)?;
    let is_long = |text: &String| text.chars().count() > MOST_WORDS;
    if is_long(&rules.closed) || is_long(&rules.thanks) {
        return Err(refuse(
            "One of the texts is too long. Shorten it.",
            "Einer der Texte ist zu lang. Kürze ihn.",
        ));
    }
    if rules
        .from
        .zip(rules.until)
        .is_some_and(|(from, until)| from >= until)
    {
        return Err(refuse(
            "The end has to be later than the start.",
            "Das Ende muss nach dem Anfang liegen.",
        ));
    }
    if rules.approval && !rules.names {
        return Err(refuse(
            "Whoever decides has to know who asks. Keep names first.",
            "Wer entscheidet, muss wissen, wer fragt. Speichere zuerst Namen.",
        ));
    }
    let is_kept = form.rules.names == rules.names && form.rules.once == rules.once;
    if !is_kept && sending::count(id)? > 0 {
        return Err(refuse(
            "There are answers already. Whether names are kept, and one answer each, stay as they are.",
            "Es gibt schon Antworten. Ob Namen gespeichert werden und eine Antwort je Person bleiben, wie sie sind.",
        ));
    }
    save(Form {
        rules: Json(rules),
        ..form
    })?;
    Ok(())
}
