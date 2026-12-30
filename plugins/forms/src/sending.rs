use std::collections::{BTreeMap, BTreeSet};

use acloud::Uuid;
use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::pages;
use acloud::prelude::*;

use crate::answer::{Values, is_sound, walk, with_gone, wrong_with};
use crate::editing::{answers_changed, locked};
use crate::language::refuse;
use crate::paper::Item;
use crate::quiz::{self, Marks};
use crate::tables::{Answer, AnswerFile, Crowd, Form, NewAnswer, NewCrowd};
use crate::visitor::{Visitor, visitor};
use crate::{approval, attached, hiding, replies, telling};

const MOST_BYTES: usize = 128 * 1024;

#[data]
pub struct Filled {
    pub values: Values,
    pub names: bool,
    #[serde(default)]
    pub code: Option<String>,
}

#[data]
pub struct Arrived {
    pub thanks: String,
    pub code: Option<String>,
    pub marks: Option<Marks>,
}

#[data]
#[derive(PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Door {
    Open,
    Early,
    Closed,
    Full,
    Nobody,
}

pub fn count(form: Id) -> Result<i64> {
    Answer::query().filter(Answer::FORM.eq(form)).count()
}

pub fn door(form: &Form) -> Result<Door> {
    let now = Timestamp::now();
    let rules = &form.rules;
    if form.state != "open" || rules.until.is_some_and(|until| now >= until) {
        return Ok(Door::Closed);
    }
    if rules.from.is_some_and(|from| now < from) {
        return Ok(Door::Early);
    }
    let is_full = match rules.most {
        Some(most) => count(form.id)? >= i64::from(most),
        None => false,
    };
    Ok(if is_full { Door::Full } else { Door::Open })
}

pub fn door_for(form: &Form, person: &str) -> Result<Door> {
    let door = door(form)?;
    if door == Door::Open && approval::is_stuck(form, person)? {
        return Ok(Door::Nobody);
    }
    Ok(door)
}

pub fn own(form: &Form, who: &Visitor) -> Result<Option<Answer>> {
    Answer::query()
        .filter(Answer::FORM.eq(form.id))
        .filter(Answer::PERSON.eq(who.person.clone()))
        .order_by_desc("id")
        .first()
}

fn crowd(form: Id) -> Result<Option<Crowd>> {
    Crowd::query().filter(Crowd::FORM.eq(form)).first()
}

pub fn has_answered(form: &Form, who: &Visitor) -> Result<bool> {
    if form.rules.names {
        return Ok(own(form, who)?.is_some());
    }
    Ok(crowd(form.id)?.is_some_and(|crowd| crowd.people.contains(&who.person)))
}

fn join_crowd(form: Id, who: &Visitor) -> Result<()> {
    let Some(mut held) = crowd(form)? else {
        let people = Json(vec![who.person.clone()]);
        Crowd::insert(NewCrowd { form, people })?;
        return Ok(());
    };
    if let Err(at) = held.people.0.binary_search(&who.person) {
        held.people.0.insert(at, who.person.clone());
        held.update()?;
    }
    Ok(())
}

pub fn full(form: &Form, except: Option<&str>) -> Result<Vec<String>> {
    let options = |item: &Item| {
        let id = item.id.clone();
        let limited = item.options.clone().into_iter();
        limited.filter_map(move |one| Some((id.clone(), one.id, one.places?)))
    };
    let limited: Vec<_> = form.paper.items.iter().flat_map(options).collect();
    if limited.is_empty() {
        return Ok(Vec::new());
    }
    let asked: BTreeSet<String> = limited.iter().map(|one| one.0.clone()).collect();
    let taken: Vec<(String, String, i64)> = statement(
        r#"SELECT "key", "pick", count(*) FROM "answer",
             jsonb_array_elements_text($2::jsonb) AS "key",
             jsonb_array_elements_text("given" -> "key" -> 'picks') AS "pick"
           WHERE "form" = $1 AND "code" <> $3 AND "state" <> 'no' GROUP BY "key", "pick""#,
    )
    .bind(form.id)
    .bind(Json(asked))
    .bind(except.unwrap_or_default().to_owned())
    .rows()?;
    let is_full = |(item, option, places): &(String, String, u32)| {
        let found = taken.iter().find(|one| one.0 == *item && one.1 == *option);
        found.map_or(0, |one| one.2) >= i64::from(*places)
    };
    let full = limited.iter().filter(|one| is_full(one));
    Ok(full.map(|one| format!("{}.{}", one.0, one.1)).collect())
}

type Faults = Vec<(String, String)>;

fn title_of(item: &Item) -> String {
    item.title.chars().take(80).collect()
}

fn faults(form: &Form, shown: &[&Item], sent: &Filled) -> Result<Faults> {
    let full = full(form, sent.code.as_deref())?;
    let mut faults = Vec::new();
    for item in shown {
        let value = sent.values.get(&item.id).cloned().unwrap_or_default();
        let title = title_of(item);
        if !is_sound(item, &value) || wrong_with(item, &value).is_some() {
            let words = refuse(
                &format!("The answer to “{title}” does not fit. Look at it again."),
                &format!("Die Antwort auf „{title}“ passt nicht. Sieh sie dir noch einmal an."),
            );
            faults.push((item.id.clone(), words.message().to_owned()));
        }
        let is_taken = |pick: &String| full.contains(&format!("{}.{pick}", item.id));
        if value.picks.iter().any(is_taken) {
            let words = refuse(
                &format!("A choice in “{title}” is full by now. Take another one."),
                &format!("Eine Auswahl bei „{title}“ ist inzwischen ausgebucht. Nimm eine andere."),
            );
            faults.push((item.id.clone(), words.message().to_owned()));
        }
    }
    Ok(faults)
}

fn closed() -> Error {
    refuse(
        "This form takes no answers right now.",
        "Dieses Formular nimmt gerade keine Antworten an.",
    )
}

fn check_door(form: &Form, who: &Visitor, sent: &Filled, before: Option<&Answer>) -> Result<()> {
    let is_open = match before {
        Some(answer) => replies::can_change(form, answer)?,
        None => door(form)? == Door::Open,
    };
    if !is_open {
        return Err(closed());
    }
    if approval::is_stuck(form, &who.person)? {
        return Err(refuse(
            "Nobody can decide about your request yet. Tell the person who made this form.",
            "Über deinen Antrag kann noch niemand entscheiden. Sag der Person Bescheid, von der das Formular ist.",
        ));
    }
    if form.rules.names != sent.names {
        return Err(refuse(
            "It has changed whether names are kept. Read what stands at the top, then send again.",
            "Es hat sich geändert, ob Namen gespeichert werden. Lies, was oben steht, und sende dann noch einmal.",
        ));
    }
    if before.is_none() && form.rules.once && has_answered(form, who)? {
        return Err(refuse(
            "You have already answered this form.",
            "Du hast dieses Formular schon ausgefüllt.",
        ));
    }
    Ok(())
}

fn asked_only(form: &Form, values: &Values, before: Option<&Answer>) -> Result<Values> {
    let shown = walk(&form.paper.items, values).into_iter().flatten();
    let asked: Vec<&str> = shown
        .filter(|item| item.kind.is_asked())
        .map(|item| item.id.as_str())
        .collect();
    let mut kept = values.clone();
    kept.retain(|id, value| asked.contains(&id.as_str()) && !value.is_empty());
    if acloud::serde_json::to_vec(&kept)?.len() > MOST_BYTES {
        return Err(refuse(
            "Your answers are too long. Shorten them.",
            "Deine Antworten sind zu lang. Kürze sie.",
        ));
    }
    Ok(match before {
        Some(before) => with_gone(&form.paper, &before.given, kept, &asked),
        None => kept,
    })
}

fn add(form: &Form, who: &Visitor, values: Values, files: &[Blob]) -> Result<Answer> {
    let names = form.rules.names;
    let (given, files) = if names {
        (values, files.to_vec())
    } else {
        attached::without_names(values, files)?
    };
    let answer = Answer::insert(NewAnswer {
        form: form.id,
        code: Uuid::random().to_string(),
        person: names.then(|| who.person.clone()),
        sent_at: names.then(Timestamp::now),
        changed_at: None,
        given: Json(given),
        by_hand: Json(BTreeMap::new()),
        state: String::new(),
        rev: 1,
        shown: names,
    })?;
    attached::keep(answer.id, &answer.given, &files, &[])?;
    hiding::show_fives(form)?;
    if !names && form.rules.once {
        join_crowd(form.id, who)?;
    }
    telling::answered(form, &who.person)?;
    Ok(answer)
}

fn change(before: Answer, values: Values, files: &[Blob]) -> Result<Answer> {
    let held = AnswerFile::query()
        .filter(AnswerFile::ANSWER.eq(before.id))
        .all()?;
    let kept = attached::let_go(held, &values)?;
    attached::keep(before.id, &values, files, &kept)?;
    Answer {
        given: Json(values),
        by_hand: Json(BTreeMap::new()),
        changed_at: Some(Timestamp::now()),
        rev: before.rev + 1,
        ..before
    }
    .update()
}

pub fn send(id: Id, sent: &Filled, files: &[Blob]) -> Result<pages::Answer> {
    visitor(id)?;
    let form = locked(id)?;
    let (who, _) = visitor(id)?;
    let before = match &sent.code {
        Some(code) => Some(replies::own(&form, &who.person, code)?),
        None => None,
    };
    check_door(&form, &who, sent, before.as_ref())?;
    let shown = walk(&form.paper.items, &sent.values).into_iter().flatten();
    let found = faults(&form, &shown.collect::<Vec<_>>(), sent)?;
    if !found.is_empty() {
        return Ok(pages::Answer::Invalid(found));
    }
    let values = asked_only(&form, &sent.values, before.as_ref())?;
    let answer = match before {
        Some(before) => change(before, values, files)?,
        None => add(&form, &who, values, files)?,
    };
    approval::ask(&form, &answer)?;
    answers_changed(id)?;
    let marks = quiz::marks(&form, &answer.given, &answer.by_hand);
    pages::data(&Arrived {
        marks: marks.filter(|_| form.rules.marks_now),
        code: form.rules.names.then_some(answer.code),
        thanks: form.rules.thanks.clone(),
    })
}
