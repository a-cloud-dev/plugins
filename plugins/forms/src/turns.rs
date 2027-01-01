use acloud::db::statement;
use acloud::notifications::Notification;
use acloud::prelude::*;

use crate::tables::{Answer, Form};

pub fn names(answer: &Answer) -> Result<Vec<String>> {
    if !matches!(answer.state.as_str(), "waiting" | "asked") {
        return Ok(Vec::new());
    }
    let open: Vec<(String,)> = statement(
        r#"SELECT "person" FROM "decider" WHERE "answer" = $1 AND NOT "agreed" ORDER BY "id""#,
    )
    .bind(answer.id)
    .rows()?;
    let ids: Vec<String> = open.into_iter().map(|(person,)| person).collect();
    let people = acloud::people(&ids)?;
    let name = |id: &String| people.iter().find(|one| one.id == *id);
    Ok(ids
        .iter()
        .filter_map(|id| name(id).map(|one| one.name.clone()))
        .collect())
}

pub fn left(form: Id) -> Result<Vec<Id>> {
    let found: Vec<(Id,)> = statement(
        r#"SELECT "id" FROM "answer" WHERE "form" = $1 AND "state" IN ('waiting', 'asked')
           AND NOT EXISTS (SELECT 1 FROM "decider" WHERE "decider"."answer" = "answer"."id"
                           AND NOT "decider"."agreed")"#,
    )
    .bind(form)
    .rows()?;
    Ok(found.into_iter().map(|(answer,)| answer).collect())
}

pub fn tell_owner(form: &Form) -> Result<()> {
    if form.deleted_at.is_some() {
        return Ok(());
    }
    let path = format!("/forms/{}/settings", form.id);
    Notification::new("undecided", form, path)
        .argument("title", form.title.clone())
        .send(std::slice::from_ref(&form.owner))?;
    Ok(())
}
