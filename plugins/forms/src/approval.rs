use acloud::db::{save, statement};
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::sharing::Grantee;

use crate::editing::{answers_changed, locked};
use crate::language::refuse;
use crate::rights;
use crate::sharing::{Who, grantee_of, take_away};
use crate::tables::{
    Answer, Approver, Decider, Form, NewApprover, NewDecider, NewStep, Office, Sheet, Step,
};
use crate::turns;

const MOST: usize = 10;
const AT_ONCE: i64 = 100;
const MOST_WORDS: usize = 2000;
const MOST_STEPS: i64 = 200;

#[data]
pub struct Spoken {
    pub word: String,
    #[serde(default)]
    pub words: String,
    #[serde(default)]
    pub rev: i64,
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
    let form = locked(id)?;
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
        if grantee != Grantee::User(form.owner.clone()) {
            office.share(&grantee, &["decide"])?;
        }
        take_up(&form)?;
    } else {
        step_down(&person, id)?;
        if !turns::left(id)?.is_empty() {
            turns::tell_owner(&form)?;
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

fn judges(form: Id, asker: Option<&String>) -> Result<Vec<String>> {
    let mut people = approvers(form)?;
    people.retain(|person| asker != Some(person));
    Ok(people)
}

fn needs_yes(form: &Form) -> bool {
    form.rules.approval && form.rules.names
}

pub fn is_stuck(form: &Form, asker: &str) -> Result<bool> {
    Ok(needs_yes(form) && judges(form.id, Some(&asker.to_owned()))?.is_empty())
}

fn put_before(form: &Form, answer: &Answer, people: &[String]) -> Result<()> {
    for person in people {
        Decider::insert(NewDecider {
            answer: answer.id,
            person: person.clone(),
            agreed: false,
        })?;
    }
    tell("request", form, answer, people)
}

pub fn ask(form: &Form, answer: &Answer) -> Result<()> {
    let people = judges(form.id, answer.person.as_ref())?;
    if !needs_yes(form) || people.is_empty() {
        return Ok(());
    }
    statement(r#"DELETE FROM "decider" WHERE "answer" = $1"#)
        .bind(answer.id)
        .execute()?;
    set_state(answer.id, "waiting")?;
    put_before(form, answer, &people)
}

fn settle(form: &Form, answer: Id, gone: &str) -> Result<()> {
    let asked = deciders(answer)?;
    let answer = Answer::get(answer)?;
    let mut people = judges(form.id, answer.person.as_ref())?;
    people.retain(|person| person != gone && asked.iter().all(|one| one.person != *person));
    let owner = &form.owner;
    if !people.is_empty() {
        no_longer_for_others(form.id, answer.id)?;
    } else if asked.is_empty() && owner != gone && answer.person.as_ref() != Some(owner) {
        people.push(owner.clone());
    }
    put_before(form, &answer, &people)
}

fn no_longer_for_others(form: Id, answer: Id) -> Result<()> {
    statement(
        r#"DELETE FROM "decider" WHERE "answer" = $1 AND NOT "agreed"
           AND "person" NOT IN (SELECT "person" FROM "approver" WHERE "form" = $2)"#,
    )
    .bind(answer)
    .bind(form)
    .execute()?;
    Ok(())
}

fn still_asked(person: &str, form: Option<Id>, most: Option<i64>) -> Result<Vec<(Id, Id)>> {
    statement(
        r#"SELECT "a"."form", "a"."id" FROM "decider" AS "d" JOIN "answer" AS "a" ON "a"."id" = "d"."answer"
           WHERE "d"."person" = $1 AND ($2::bigint IS NULL OR "a"."form" = $2)
             AND "a"."state" IN ('waiting', 'asked') ORDER BY "a"."form", "a"."id" LIMIT $3"#,
    )
    .bind(person.to_owned())
    .bind(form)
    .bind(most)
    .rows()
}

pub fn step_down(person: &str, form: Id) -> Result<()> {
    let open = still_asked(person, Some(form), None)?;
    statement(
        r#"DELETE FROM "decider" WHERE "person" = $1
           AND "answer" IN (SELECT "id" FROM "answer" WHERE "form" = $2)"#,
    )
    .bind(person.to_owned())
    .bind(form)
    .execute()?;
    for (form, answer) in open {
        settle(&locked(form)?, answer, person)?;
    }
    Ok(())
}

pub fn decides_no_more(person: &str) -> Result<()> {
    loop {
        let some = still_asked(person, None, Some(AT_ONCE))?;
        if some.is_empty() {
            break;
        }
        for (form, answer) in some {
            let form = locked(form)?;
            statement(r#"DELETE FROM "decider" WHERE "person" = $1 AND "answer" = $2"#)
                .bind(person.to_owned())
                .bind(answer)
                .execute()?;
            settle(&form, answer, person)?;
            save()?;
        }
    }
    statement(r#"DELETE FROM "decider" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()?;
    save()
}

fn take_up(form: &Form) -> Result<()> {
    let open: Vec<(Id,)> = statement(
        r#"SELECT "id" FROM "answer" WHERE "form" = $1 AND "state" IN ('waiting', 'asked')
           ORDER BY "id""#,
    )
    .bind(form.id)
    .rows()?;
    open.into_iter()
        .try_for_each(|(answer,)| settle(form, answer, ""))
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

fn unseen() -> Error {
    refuse(
        "The request has changed since you opened it. Read it again, then decide.",
        "Der Antrag hat sich geändert, seit du ihn geöffnet hast. Lies ihn noch einmal und entscheide dann.",
    )
}

fn close(form: &Form, answer: Id) -> Result<()> {
    let answer = Answer::get(answer)?;
    let is_open = matches!(answer.state.as_str(), "waiting" | "asked");
    if !is_open || !deciders(answer.id)?.iter().all(|one| one.agreed) {
        return Ok(());
    }
    set_state(answer.id, "yes")?;
    let asker: Vec<String> = answer.person.iter().cloned().collect();
    tell("agreed", form, &answer, &asker)
}

fn reply(form: &Form, answer: &Answer) -> Result<()> {
    set_state(answer.id, "waiting")?;
    statement(r#"UPDATE "answer" SET "rev" = "rev" + 1 WHERE "id" = $1"#)
        .bind(answer.id)
        .execute()?;
    let deciders = deciders(answer.id)?.into_iter();
    let to: Vec<String> = deciders.map(|one| one.person).collect();
    tell("replied", form, answer, &to)
}

pub fn say(form: &Form, answer: &Answer, spoken: &Spoken) -> Result<()> {
    let me = me()?.id;
    let state = answer.state.as_str();
    let is_own = answer.person.as_ref() == Some(&me);
    let mine = decider(answer.id, &me)?.filter(|_| !is_own);
    check(answer.id, spoken)?;
    let asker: Vec<String> = answer.person.iter().cloned().collect();
    let can_decide = matches!(state, "waiting" | "asked");
    if can_decide && mine.is_some() && spoken.rev != answer.rev {
        return Err(unseen());
    }
    match (spoken.word.as_str(), mine) {
        ("reply", _) if is_own && state == "asked" => reply(form, answer)?,
        ("yes", Some(held)) if can_decide && !held.agreed => {
            Decider {
                agreed: true,
                ..held
            }
            .update()?;
            close(form, answer.id)?;
        }
        ("no", Some(_)) if can_decide => {
            set_state(answer.id, "no")?;
            tell("refused", form, answer, &asker)?;
        }
        ("ask", Some(_)) if can_decide => {
            set_state(answer.id, "asked")?;
            tell("asked", form, answer, &asker)?;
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
