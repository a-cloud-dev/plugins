use acloud::db::statement;
use acloud::directory::{self, PartyKind};
use acloud::prelude::*;

use super::{Base, Moment, Somebody};
use crate::order::ORDER;
use crate::own::{Sort, one, valid};
use crate::parts;
use crate::shelf::{Group, label};
use crate::words::Words;

const MOST: i64 = 50;
const LONGEST: usize = 200;
const MOST_DAYS: i64 = 11_000;
const MOST_PEOPLE: usize = 20;
const FOUND: u32 = 20;

#[data]
#[derive(Clone, Debug, Default)]
#[serde(default)]
pub struct NewWorkflow {
    pub moment: Moment,
    pub base: Base,
    pub days: i64,
    pub sender: String,
    pub words: String,
    pub is_kind: String,
    pub has_tag: String,
    pub place: Option<i64>,
    pub names: String,
    pub kind: String,
    pub tag: String,
    pub takes: String,
    pub tells_me: bool,
    pub people: Vec<String>,
    pub note: String,
    pub if_field: Option<i64>,
    pub if_holds: Option<String>,
    pub if_least: Option<String>,
    pub if_most: Option<String>,
    pub own: Option<i64>,
    pub own_text: Option<String>,
    pub day_field: Option<i64>,
}

impl NewWorkflow {
    fn check(&self) -> Result<()> {
        let is_said = |text: &String| !text.trim().is_empty();
        let has_condition = [&self.sender, &self.is_kind, &self.has_tag]
            .into_iter()
            .any(is_said)
            || self.place.is_some()
            || self.if_field.is_some()
            || !Words::of(&self.words).wanted.is_empty();
        if !has_condition && self.moment == Moment::Fits {
            return Err(Error::invalid("a rule needs a condition"));
        }
        let has_result = [&self.names, &self.kind, &self.tag, &self.takes]
            .into_iter()
            .any(is_said)
            || self.own.is_some()
            || self.tells_me
            || !self.people.is_empty();
        if !has_result {
            return Err(Error::invalid("a rule needs a result"));
        }
        if is_said(&self.tag) && self.tag.trim() == self.takes.trim() {
            return Err(Error::invalid("a rule cannot set and take the same tag"));
        }
        let is_long = |text: &String| text.trim().chars().count() > LONGEST;
        if is_long(&self.words) || is_long(&self.note) {
            return Err(Error::invalid("these are too many words"));
        }
        if self.days.abs() > MOST_DAYS {
            return Err(Error::invalid("these are too many days"));
        }
        Ok(())
    }
}

pub fn keep(old: Option<i64>, new: &NewWorkflow) -> Result<()> {
    new.check()?;
    let person = me()?;
    if let Some(place) = new.place {
        own_place(&person.id, place)?;
    }
    let own_text = own_fields(&person.id, new)?;
    if let Some(old) = old
        && drop_rule(&person.id, old)? == 0
    {
        return Err(Error::not_found());
    }
    let is_day = new.moment == Moment::Day;
    let made = statement(
        r#"INSERT INTO "rule" ("person", "sender", "words", "kind", "tag", "moment", "base",
                               "days", "is_kind", "has_tag", "place", "names", "takes",
                               "tells_me", "note", "made", "zone", "looked", "maker",
                               "if_field", "if_holds", "if_least", "if_most", "own", "own_text",
                               "day_field")
           SELECT $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17,
                  to_char((now() AT TIME ZONE $17) - interval '8 hours', 'YYYY-MM-DD'), $19,
                  $20, $21, $22, $23, $24, $25, $26
           WHERE (SELECT count(*) FROM "rule" WHERE "person" = $1) < $18 RETURNING "id""#,
    )
    .bind(person.id.clone())
    .bind(label(&person.id, Group::Sender, &new.sender)?)
    .bind(new.words.trim().to_owned())
    .bind(label(&person.id, Group::Kind, &new.kind)?)
    .bind(label(&person.id, Group::Tag, &new.tag)?)
    .bind(new.moment.name().to_owned())
    .bind(new.base.name().to_owned())
    .bind(if is_day { new.days } else { 0 })
    .bind(label(&person.id, Group::Kind, &new.is_kind)?)
    .bind(label(&person.id, Group::Tag, &new.has_tag)?)
    .bind(new.place)
    .bind(label(&person.id, Group::Sender, &new.names)?)
    .bind(label(&person.id, Group::Tag, &new.takes)?)
    .bind(new.tells_me)
    .bind(new.note.trim().to_owned())
    .bind(Timestamp::now())
    .bind(person.time_zone.unwrap_or_else(|| "UTC".to_owned()))
    .bind(MOST)
    .bind(person.name)
    .bind(new.if_field)
    .bind(new.if_holds.clone().filter(|_| new.if_field.is_some()))
    .bind(new.if_least.clone().filter(|_| new.if_field.is_some()))
    .bind(new.if_most.clone().filter(|_| new.if_field.is_some()))
    .bind(new.own)
    .bind(own_text)
    .bind(new.day_field.filter(|_| is_day && new.base == Base::Own))
    .one::<(i64,)>()?;
    let Some((rule,)) = made else {
        return Err(Error::invalid("there are too many rules already"));
    };
    listen(&person.id, rule, &new.people)?;
    statement(r#"UPDATE "document" SET "is_stale" = true WHERE "person" = $1"#)
        .bind(person.id)
        .execute()?;
    parts::tell(ORDER, "")
}

fn own_fields(person: &str, new: &NewWorkflow) -> Result<Option<String>> {
    if let Some(field) = new.if_field {
        one(person, field)?;
    }
    let is_own_day = new.moment == Moment::Day && new.base == Base::Own;
    if is_own_day {
        let field = new
            .day_field
            .ok_or_else(|| Error::invalid("a day needs a field"))?;
        if one(person, field)?.sort != Sort::Day {
            return Err(Error::invalid("this field is no day"));
        }
    }
    let Some(field) = new.own else {
        return Ok(None);
    };
    let text = new.own_text.as_deref().unwrap_or_default();
    valid(&one(person, field)?, text)?
        .map(|kept| Some(kept.text))
        .ok_or_else(|| Error::invalid("this field needs a value"))
}

fn own_place(person: &str, place: i64) -> Result<()> {
    statement(r#"SELECT "id" FROM "place" WHERE "id" = $1 AND "person" = $2"#)
        .bind(place)
        .bind(person.to_owned())
        .one::<(i64,)>()?
        .map(|_| ())
        .ok_or_else(Error::not_found)
}

fn listen(person: &str, rule: i64, people: &[String]) -> Result<()> {
    let mut ids: Vec<String> = people.iter().filter(|id| *id != person).cloned().collect();
    ids.sort();
    ids.dedup();
    if ids.is_empty() {
        return Ok(());
    }
    if ids.len() > MOST_PEOPLE {
        return Err(Error::invalid("these are too many people"));
    }
    if acloud::people(&ids)?.len() < ids.len() {
        return Err(Error::invalid("this person is not there"));
    }
    statement(
        r#"INSERT INTO "listener" ("rule", "person")
           SELECT $1, e FROM jsonb_array_elements_text($2) AS e"#,
    )
    .bind(rule)
    .bind(Json(ids))
    .execute()
    .map(|_| ())
}

pub fn find_people(words: &str) -> Result<Vec<Somebody>> {
    let own = me()?.id;
    if words.trim().is_empty() {
        return Ok(Vec::new());
    }
    let found = directory::find(words.trim(), FOUND)?.into_iter();
    let people = found.filter(|one| one.kind == PartyKind::User && one.id != own);
    Ok(people
        .map(|one| Somebody {
            id: one.id,
            name: one.name,
        })
        .collect())
}

pub fn drop_rule(person: &str, id: i64) -> Result<u64> {
    statement(r#"DELETE FROM "rule" WHERE "id" = $1 AND "person" = $2"#)
        .bind(id)
        .bind(person.to_owned())
        .execute()
}
