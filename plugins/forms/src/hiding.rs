use acloud::db::statement;
use acloud::prelude::*;

use crate::tables::{Answer, Form};

pub const FIVE: i64 = 5;

pub fn hidden(form: Id) -> Result<i64> {
    Answer::query()
        .filter(Answer::FORM.eq(form))
        .filter(Answer::SHOWN.eq(false))
        .count()
}

pub fn show_fives(form: &Form) -> Result<()> {
    if form.rules.names || hidden(form.id)? < FIVE {
        return Ok(());
    }
    statement(r#"UPDATE "answer" SET "shown" = true WHERE "form" = $1 AND NOT "shown""#)
        .bind(form.id)
        .execute()?;
    Ok(())
}
