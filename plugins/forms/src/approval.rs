use acloud::db::statement;
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::sharing::Grantee;

use crate::editing::answers_changed;
use crate::language::refuse;
use crate::rights;
use crate::sharing::{Who, grantee_of, take_away};
use crate::tables::{
    Answer, Approver, Decider, Form, NewApprover, NewDecider, NewStep, Office, Sheet, Step,
};

const MOST: usize = 10;
const MOST_WORDS: usize = 2000;
const MOST_STEPS: i64 = 200;

#[data]
pub struct Spoken {
    pub word: String,
    #[serde(default)]
    pub words: String,
}

#[data]
pub struct Chosen {
    pub id: String,
    pub on: bool,
}

#[data]
pub struct StepRow {
    pub name: String,
    pub word: String,
    pub words: String,
    pub at: Timestamp,
}

pub fn approvers(form: Id) -> Result<Vec<String>> {
    let found = Approver::query()
        .filter(Approver::FORM.eq(form))
        .order_by("id")
        .all()?;
    Ok(found.into_iter().map(|one| one.person).collect())
}

pub fn list(form: Id) -> Result<Vec<Who>> {
    let people = acloud::people(&approvers(form)?)?;
    let who = |person: acloud::Person| Who {
        id: format!("person-{}", person.id),
        name: person.name,
        group: false,
    };
    Ok(people.into_iter().map(who).collect())
}

pub fn choose(id: Id, chosen: &Chosen) -> Result<Vec<Who>> {
    let held = rights::to_edit(id)?;
    if !held.mine.share {
        return Err(Error::denied());
    }
    let grantee = grantee_of(&chosen.id)?;
    let Grantee::User(person) = grantee.clone() else {
        return Err(Error::not_found());
    };
    let known = approvers(id)?;
    let office = Office::item(id);
    statement(r#"DELETE FROM "approver" WHERE "form" = $1 AND "person" = $2"#)
        .bind(id)
        .bind(person.clone())
        .execute()?;
    take_away(&office, &grantee)?;
    if chosen.on {
        if acloud::directory::lookup(std::slice::from_ref(&grantee))?.is_empty() {
            return Err(Error::not_found());
        }
        if known.len() >= MOST {
            return Err(refuse(
                "At most 10 people can decide.",
                "Höchstens 10 Personen können entscheiden.",
            ));
        }
        Approver::insert(NewApprover { form: id, person })?;
        if grantee != Grantee::User(held.form.owner) {
            office.share(&grantee, &["decide"])?;
        }
    }
    list(id)
}

pub fn path(code: &str) -> String {
    format!("/a/{code}")
}

fn tell(kind: &str, form: &Form, answer: &Answer, to: &[String]) -> Result<()> {
    if to.is_empty() {
        return Ok(());
    }
    let is_office = matches!(kind, "request" | "replied");
    let about = if is_office {
        Office::item(form.id)
    } else {
        Sheet::item(form.id)
    };
    Notification::new(kind, &about, path(&answer.code))
        .argument("title", form.title.clone())
        .send(to)?;
    Ok(())
}

pub fn ask(form: &Form, answer: &Answer) -> Result<()> {
    let mut people = approvers(form.id)?;
    if people.len() > 1 {
        people.retain(|person| answer.person.as_ref() != Some(person));
    }
    if !form.rules.approval || !form.rules.names || people.is_empty() {
        return Ok(());
    }
    statement(r#"DELETE FROM "decider" WHERE "answer" = $1"#)
        .bind(answer.id)
        .execute()?;
    for person in &people {
        Decider::insert(NewDecider {
            answer: answer.id,
            person: person.clone(),
            agreed: false,
        })?;
    }
    set_state(answer.id, "waiting")?;
    tell("request", form, answer, &people)
}

fn set_state(answer: Id, state: &str) -> Result<()> {
    statement(r#"UPDATE "answer" SET "state" = $2 WHERE "id" = $1"#)
        .bind(answer)
        .bind(state.to_owned())
        .execute()?;
    Ok(())
}

pub fn decider(answer: Id, person: &str) -> Result<Option<Decider>> {
    Decider::query()
        .filter(Decider::ANSWER.eq(answer))
        .filter(Decider::PERSON.eq(person.to_owned()))
        .first()
}

fn deciders(answer: Id) -> Result<Vec<Decider>> {
    Decider::query().filter(Decider::ANSWER.eq(answer)).all()
}

pub fn steps(answer: Id) -> Result<Vec<StepRow>> {
    let found = Step::query()
        .filter(Step::ANSWER.eq(answer))
        .order_by("id")
        .all()?;
    let mut ids: Vec<String> = found.iter().map(|step| step.person.clone()).collect();
    ids.sort_unstable();
    ids.dedup();
    let people = acloud::people(&ids)?;
    let name = |id: &str| people.iter().find(|one| one.id == id);
    let row = |step: Step| StepRow {
        name: name(&step.person).map_or_else(String::new, |one| one.name.clone()),
        word: step.word,
        words: step.words,
        at: step.at,
    };
    Ok(found.into_iter().map(row).collect())
}

fn check(answer: Id, spoken: &Spoken) -> Result<()> {
    let needs = matches!(spoken.word.as_str(), "ask" | "reply");
    let size = spoken.words.chars().count();
    if (needs && spoken.words.trim().is_empty()) || size > MOST_WORDS {
        return Err(refuse(
            "Write a few words, 2,000 characters at most.",
            "Schreib ein paar Worte, höchstens 2.000 Zeichen.",
        ));
    }
    if Step::query().filter(Step::ANSWER.eq(answer)).count()? >= MOST_STEPS {
        return Err(refuse(
            "There are 200 entries already. Decide now.",
            "Es gibt schon 200 Einträge. Entscheide jetzt.",
        ));
    }
    Ok(())
}

fn over() -> Error {
    refuse(
        "This has been decided meanwhile, or it is not your turn. Load the page again.",
        "Das ist inzwischen entschieden, oder du bist nicht dran. Lade die Seite neu.",
    )
}

pub fn close(answer: Id) -> Result<()> {
    let answer = Answer::get(answer)?;
    let is_open = matches!(answer.state.as_str(), "waiting" | "asked");
    if !is_open || !deciders(answer.id)?.iter().all(|one| one.agreed) {
        return Ok(());
    }
    set_state(answer.id, "yes")?;
    let asker: Vec<String> = answer.person.iter().cloned().collect();
    tell("agreed", &Form::get(answer.form)?, &answer, &asker)
}

pub fn say(answer: &Answer, spoken: &Spoken) -> Result<()> {
    let me = me()?.id;
    let locked: Option<(String,)> =
        statement(r#"SELECT "state" FROM "answer" WHERE "id" = $1 FOR UPDATE"#)
            .bind(answer.id)
            .one()?;
    let state = locked.map(|row| row.0).unwrap_or_default();
    let mine = decider(answer.id, &me)?;
    let form = Form::get(answer.form)?;
    let is_own = answer.person.as_ref() == Some(&me);
    check(answer.id, spoken)?;
    let asker: Vec<String> = answer.person.iter().cloned().collect();
    let can_decide = matches!(state.as_str(), "waiting" | "asked");
    match (spoken.word.as_str(), mine) {
        ("reply", _) if is_own && state == "asked" => {
            set_state(answer.id, "waiting")?;
            let to: Vec<String> = deciders(answer.id)?
                .into_iter()
                .map(|one| one.person)
                .collect();
            tell("replied", &form, answer, &to)?;
        }
        ("yes", Some(held)) if can_decide && !held.agreed => {
            Decider {
                agreed: true,
                ..held
            }
            .update()?;
            close(answer.id)?;
        }
        ("no", Some(_)) if can_decide => {
            set_state(answer.id, "no")?;
            tell("refused", &form, answer, &asker)?;
        }
        ("ask", Some(_)) if can_decide => {
            set_state(answer.id, "asked")?;
            tell("asked", &form, answer, &asker)?;
        }
        _ => return Err(over()),
    }
    Step::insert(NewStep {
        answer: answer.id,
        person: me,
        word: spoken.word.clone(),
        words: spoken.words.trim().to_owned(),
        at: Timestamp::now(),
    })?;
    answers_changed(answer.form)
}
