use acloud::db::{save, statement};
use acloud::prelude::*;

use crate::editing::locked;
use crate::language::{Speaker, pick, refuse};
use crate::paper::{Head, Paper, Retired, Rules};
use crate::starters;
use crate::tables::{Form, NewForm};
use crate::{brands, designs, finding, pictures, results, rights};

const MOST_FORMS: i64 = 2000;
const TITLE: usize = 180;
const MIDDLE: u32 = 50;

pub fn make(owner: &Speaker, head: Head, paper: Paper, rules: Rules) -> Result<Form> {
    if Form::query()
        .filter(Form::OWNER.eq(owner.id.clone()))
        .count()?
        >= MOST_FORMS
    {
        return Err(refuse(
            "You have 2,000 forms. Delete some for good first.",
            "Du hast 2.000 Formulare. Lösche zuerst einige endgültig.",
        ));
    }
    let now = Timestamp::now();
    let form = Form::insert(NewForm {
        owner: owner.id.clone(),
        title: head.title.clone(),
        head: Json(head),
        paper: Json(paper),
        retired: Json(Retired::default()),
        rules: Json(rules),
        brand: brands::standard()?,
        state: "draft".to_owned(),
        wide: false,
        rev: 1,
        news: 0,
        reminded_at: None,
        created_at: now,
        edited_at: now,
        deleted_at: None,
    })?;
    rights::register(form.id)?;
    finding::write(&form)?;
    Ok(form)
}

pub fn start(name: &str) -> Result<Id> {
    let owner = Speaker::me()?;
    let made = starters::make(name, owner.is_german());
    let form = make(&owner, made.head, made.paper, made.rules)?;
    let id = form.id;
    if let Some(cover) = designs::of_starter(name).filter(|_| form.brand.is_none()) {
        let mut form = form;
        form.head.picture = Some(designs::draw(id, cover)?);
        form.head.position = MIDDLE;
        form.update()?;
    }
    Ok(id)
}

pub fn copy(id: Id) -> Result<Id> {
    let from = rights::held(id)?.form;
    let owner = Speaker::me()?;
    let (mut head, mut paper) = (from.head.0, from.paper.0);
    let title: String = head.title.chars().take(TITLE).collect();
    let copied = pick(owner.is_german(), "Kopie von", "Copy of");
    head.title = format!("{copied} {title}").trim().to_owned();
    let form = make(&owner, head.clone(), paper.clone(), from.rules.0)?;
    pictures::copy(id, form.id, &mut head, &mut paper.items)?;
    Form {
        head: Json(head),
        paper: Json(paper),
        brand: brands::usable(from.brand)?,
        ..form
    }
    .update()?;
    Ok(form.id)
}

pub fn put_away(id: Id, is_away: bool) -> Result<()> {
    rights::owned(id)?;
    let form = locked(id)?;
    let form = Form {
        deleted_at: is_away.then(Timestamp::now),
        ..form
    }
    .update()?;
    finding::write(&form)?;
    acloud::live::changed(&form)
}

pub fn erase(id: Id) -> Result<()> {
    let form = rights::owned(id)?;
    if form.deleted_at.is_none() {
        return Err(refuse(
            "Delete the form first, then empty the bin.",
            "Lösche zuerst das Formular, dann leere den Papierkorb.",
        ));
    }
    finding::forget(id)?;
    drop_rows(id)?;
    save()?;
    rights::unregister(id)
}

pub fn drop_answers(id: Id) -> Result<()> {
    results::drop_files(id)?;
    statement(r#"DELETE FROM "answer" WHERE "form" = $1"#)
        .bind(id)
        .execute()?;
    Ok(())
}

pub fn drop_rows(id: Id) -> Result<()> {
    results::drop_files(id)?;
    pictures::drop_all(id)?;
    statement(r#"DELETE FROM "form" WHERE "id" = $1"#)
        .bind(id)
        .execute()?;
    Ok(())
}
