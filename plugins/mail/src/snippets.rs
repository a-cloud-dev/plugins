use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::doc;
use crate::language::refuse;
use crate::mailbox;
use crate::tables::{NewSignature, NewTemplate, Signature, Template};

const MOST: i64 = 50;
const LONGEST_BODY: usize = 100_000;
const LONGEST_PLAIN: usize = 4000;

#[data]
pub struct TemplateInput {
    pub name: String,
    #[serde(default)]
    pub subject: String,
    pub body: Value,
}

#[data]
pub struct TemplateRow {
    pub id: Id,
    pub name: String,
    pub subject: String,
    pub body: Value,
}

#[data]
pub struct SignatureInput {
    pub name: String,
    pub body: Value,
    #[serde(default)]
    pub for_new: bool,
    #[serde(default)]
    pub for_replies: bool,
}

#[data]
#[derive(Clone)]
pub struct SignatureRow {
    pub id: Id,
    pub name: String,
    pub body: Value,
    pub for_new: bool,
    pub for_replies: bool,
}

fn check(name: &str, body: &Value) -> Result<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(refuse(
            "Use a name of 1 to 80 characters.",
            "Nimm einen Namen mit 1 bis 80 Zeichen.",
        ));
    }
    if body.to_string().len() > LONGEST_BODY {
        return Err(refuse("The text is too long.", "Der Text ist zu lang."));
    }
    Ok(name.to_owned())
}

fn taken() -> Error {
    refuse("This name exists already.", "Diesen Namen gibt es schon.")
}

fn full() -> Error {
    refuse("There are 50 already.", "Es gibt schon 50 davon.")
}

pub fn templates(person: &str) -> Result<Vec<TemplateRow>> {
    let rows = Template::query()
        .filter(Template::PERSON.eq(person.to_owned()))
        .order_by(Template::NAME)
        .all()?;
    let rows = rows.into_iter().map(|row| TemplateRow {
        id: row.id,
        name: row.name,
        subject: row.subject,
        body: row.body.0,
    });
    Ok(rows.collect())
}

pub fn save_template(person: &str, id: Option<Id>, input: TemplateInput) -> Result<Id> {
    let name = check(&input.name, &input.body)?;
    let own = templates(person)?;
    if own.iter().any(|row| row.name == name && Some(row.id) != id) {
        return Err(taken());
    }
    let Some(id) = id else {
        if own.len() as i64 >= MOST {
            return Err(full());
        }
        let made = Template::insert(NewTemplate {
            person: person.to_owned(),
            name,
            subject: input.subject,
            body: Json(input.body),
        })?;
        return Ok(made.id);
    };
    let row = Template::get(id)?;
    if row.person != person {
        return Err(Error::not_found());
    }
    let row = Template {
        name,
        subject: input.subject,
        body: Json(input.body),
        ..row
    };
    row.update().map(|row| row.id)
}

pub fn delete_template(person: &str, id: Id) -> Result<()> {
    if Template::get(id)?.person != person {
        return Err(Error::not_found());
    }
    Template::delete(id)
}

fn own_signatures(person: &str) -> Result<Vec<Signature>> {
    Signature::query()
        .filter(Signature::PERSON.eq(person.to_owned()))
        .order_by(Signature::ID)
        .all()
}

pub fn signatures(person: &str) -> Result<Vec<SignatureRow>> {
    let mut rows = own_signatures(person)?;
    if rows.is_empty() {
        let plain = mailbox::signature()?;
        if !plain.trim().is_empty() {
            let name = crate::language::say("My signature", "Meine Signatur");
            rows.push(Signature::insert(NewSignature {
                person: person.to_owned(),
                name: name.to_owned(),
                body: Json(doc::from_text(&plain)),
                for_new: true,
                for_replies: true,
            })?);
        }
    }
    let rows = rows.into_iter().map(|row| SignatureRow {
        id: row.id,
        name: row.name,
        body: row.body.0,
        for_new: row.for_new,
        for_replies: row.for_replies,
    });
    Ok(rows.collect())
}

fn share_plain(person: &str) -> Result<()> {
    let rows = own_signatures(person)?;
    let main = rows.iter().find(|row| row.for_new);
    let plain = main.map_or_else(String::new, |row| doc::text(&row.body.0));
    let mut end = plain.len().min(LONGEST_PLAIN);
    while !plain.is_char_boundary(end) {
        end -= 1;
    }
    mailbox::set_signature(&plain[..end])
}

pub fn save_signature(person: &str, id: Option<Id>, input: SignatureInput) -> Result<()> {
    let name = check(&input.name, &input.body)?;
    let own = own_signatures(person)?;
    if own.iter().any(|row| row.name == name && Some(row.id) != id) {
        return Err(taken());
    }
    if id.is_none() && own.len() as i64 >= MOST {
        return Err(full());
    }
    let mut current = None;
    for row in own {
        if Some(row.id) == id {
            current = Some(row);
            continue;
        }
        let steps_back = (row.for_new && input.for_new) || (row.for_replies && input.for_replies);
        if steps_back {
            Signature {
                for_new: row.for_new && !input.for_new,
                for_replies: row.for_replies && !input.for_replies,
                ..row
            }
            .update()?;
        }
    }
    match (id, current) {
        (Some(_), None) => return Err(Error::not_found()),
        (_, Some(row)) => {
            Signature {
                name,
                body: Json(input.body),
                for_new: input.for_new,
                for_replies: input.for_replies,
                ..row
            }
            .update()?;
        }
        (None, None) => {
            Signature::insert(NewSignature {
                person: person.to_owned(),
                name,
                body: Json(input.body),
                for_new: input.for_new,
                for_replies: input.for_replies,
            })?;
        }
    }
    share_plain(person)
}

pub fn delete_signature(person: &str, id: Id) -> Result<()> {
    if Signature::get(id)?.person != person {
        return Err(Error::not_found());
    }
    Signature::delete(id)?;
    share_plain(person)
}
