use std::time::Duration;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::notifications::Notification;
use acloud::prelude::*;

use crate::address::encoded;
use crate::source::still;

const QUIET: Duration = Duration::from_secs(5);
const PATIENCE: Duration = Duration::from_secs(60);
const AT_ONCE: i64 = 10;
const FEW: usize = 3;
const LONGEST: usize = 120;
const FILE: &str = "files.entry";

struct Teller {
    rule: i64,
    person: String,
    name: String,
    tells_me: bool,
    note: String,
}

pub struct Thing {
    pub document: i64,
    file: String,
    name: String,
    pub title: String,
}

impl Thing {
    pub fn subject(&self) -> Subject {
        Subject::new(FILE, &self.file)
    }
}

pub fn is_waiting() -> Result<bool> {
    let waiting = statement(r#"SELECT EXISTS (SELECT 1 FROM "telling")"#).one::<(bool,)>()?;
    Ok(waiting.is_some_and(|(is_waiting,)| is_waiting))
}

pub fn tell_some() -> Result<bool> {
    let now = Timestamp::now();
    let next = statement(
        r#"SELECT r."id", r."person", r."tells_me", r."note", r."maker" FROM "telling" t
           JOIN "rule" r ON r."id" = t."rule" GROUP BY r."tenant", r."id"
           HAVING max(t."made") < $1 OR min(t."made") < $2 ORDER BY min(t."made") LIMIT 1"#,
    )
    .bind(now.minus(QUIET))
    .bind(now.minus(PATIENCE))
    .one::<(i64, String, bool, String, String)>()?;
    let Some((rule, person, tells_me, note, name)) = next else {
        return Ok(false);
    };
    let things = things(rule, &person)?;
    let teller = Teller {
        rule,
        name,
        person,
        tells_me,
        note,
    };
    if things.is_empty() {
        return Ok(true);
    }
    if let Err(error) = teller.tell(&things) {
        if error.kind() == ErrorKind::Unavailable {
            return Err(error);
        }
        acloud::log::warn!("a notice was not sent: {:?}", error.kind());
    }
    Ok(true)
}

type Row = (i64, String, String, Option<String>, Option<String>);

fn things(rule: i64, person: &str) -> Result<Vec<Thing>> {
    let next: Vec<(i64,)> = statement(
        r#"DELETE FROM "telling" WHERE "id" IN (SELECT "id" FROM "telling"
                   WHERE "rule" = $1 ORDER BY "made", "id" LIMIT $2) RETURNING "document""#,
    )
    .bind(rule)
    .bind(AT_ONCE)
    .rows()?;
    things_of(
        person,
        &next.into_iter().map(|(id,)| id).collect::<Vec<_>>(),
    )
}

pub fn things_of(person: &str, ids: &[i64]) -> Result<Vec<Thing>> {
    let rows: Vec<Row> = statement(
        r#"SELECT d."id", w."file", w."name",
                  CASE WHEN strpos(d."settled", 's') > 0 OR d."guessed_sender" IS NOT NULL
                       THEN l."name" ELSE w."facts"->>'sender' END,
                  CASE WHEN strpos(d."settled", 'n') > 0 THEN d."number"
                       ELSE w."facts"->>'number' END
           FROM "document" d
           JOIN "place" p ON p."id" = d."place" JOIN "paper" w ON w."id" = d."paper"
           LEFT JOIN "label" l ON l."id" = CASE WHEN strpos(d."settled", 's') > 0
                                                THEN d."sender" ELSE d."guessed_sender" END
           WHERE d."person" = $1
             AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)
           ORDER BY d."id""#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .rows()?;
    let mut things = Vec::new();
    let files: Vec<String> = rows.iter().map(|row| row.1.clone()).collect();
    let seen = still(Some(person), &files)?;
    for (document, file, name, sender, number) in rows {
        if !seen.contains(&file) {
            continue;
        }
        let title = match (sender, number) {
            (Some(sender), Some(number)) => format!("{sender}, {number}"),
            (Some(sender), None) => sender,
            _ => name.clone(),
        };
        things.push(Thing {
            document,
            file,
            name,
            title,
        });
    }
    Ok(things)
}

pub fn short(text: &str) -> String {
    text.chars().take(LONGEST).collect()
}

impl Teller {
    fn tell(&self, things: &[Thing]) -> Result<()> {
        if self.tells_me && !self.bundled(things, &self.person)? {
            for thing in things {
                self.about(thing, true)
                    .send(std::slice::from_ref(&self.person))?;
            }
        }
        let listeners: Vec<(String,)> =
            statement(r#"SELECT "person" FROM "listener" WHERE "rule" = $1 ORDER BY "id""#)
                .bind(self.rule)
                .rows()?;
        let mut left = Vec::new();
        for (person,) in listeners {
            if !self.bundled(things, &person)? {
                left.push(person);
            }
        }
        if left.is_empty() {
            return Ok(());
        }
        for thing in things {
            self.about(thing, false).send(&left)?;
        }
        Ok(())
    }

    fn bundled(&self, things: &[Thing], to: &str) -> Result<bool> {
        let Some((first, others)) = things.split_first().filter(|_| things.len() > FEW) else {
            return Ok(false);
        };
        let is_own = to == self.person;
        let path = if is_own {
            "/?order=added".to_owned()
        } else {
            told_path(first)
        };
        let all = Notification::new(self.kind(is_own, true), first.subject(), path);
        let all = others.iter().fold(all, |all, one| all.about(one.subject()));
        let sent = self
            .worded(all, first, is_own)
            .argument("count", things.len().to_string())
            .send(&[to.to_owned()])?;
        Ok(sent > 0)
    }

    fn about(&self, thing: &Thing, is_own: bool) -> Notification {
        let (path, title) = if is_own {
            (format!("/?one={}", thing.document), &thing.title)
        } else {
            (told_path(thing), &thing.name)
        };
        let one = Notification::new(self.kind(is_own, false), thing.subject(), path);
        self.worded(one, thing, is_own)
            .argument("title", short(title))
    }

    fn kind(&self, is_own: bool, is_many: bool) -> &'static str {
        match (is_own, is_many, self.note.is_empty()) {
            (true, false, true) => "fits",
            (true, false, false) => "fits_note",
            (true, true, true) => "fits_many",
            (true, true, false) => "fits_many_note",
            (false, false, true) => "told",
            (false, false, false) => "told_note",
            (false, true, true) => "told_many",
            (false, true, false) => "told_many_note",
        }
    }

    fn worded(&self, one: Notification, thing: &Thing, is_own: bool) -> Notification {
        let one = one.key(format!("rule-{}-{}", self.rule, thing.document));
        let one = if is_own {
            one
        } else {
            one.argument("person", short(&self.name))
        };
        if self.note.is_empty() {
            one
        } else {
            one.argument("note", self.note.clone())
        }
    }
}

fn told_path(thing: &Thing) -> String {
    let name = encoded(&thing.name);
    format!("/told/{}?name={name}", thing.file)
}
