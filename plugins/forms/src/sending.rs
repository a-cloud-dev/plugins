use std::collections::BTreeMap;

use acloud::Uuid;
use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::pages;
use acloud::prelude::*;

use crate::answer::{Values, is_sound, walk, wrong_with};
use crate::editing::{answers_changed, locked};
use crate::language::refuse;
use crate::paper::Item;
use crate::tables::{Answer, AnswerFile, Crowd, Form, NewAnswer, NewAnswerFile, NewCrowd};
use crate::telling;
use crate::visitor::{Visitor, visitor};

const MOST_BYTES: usize = 128 * 1024;

#[data]
pub struct Filled {
    pub values: Values,
    pub names: bool,
}

#[data]
#[derive(PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Door {
    Open,
    Early,
    Closed,
    Full,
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

pub fn left(form: &Form) -> Result<BTreeMap<String, i64>> {
    let mut left = BTreeMap::new();
    for item in &form.paper.items {
        for option in &item.options {
            let Some(places) = option.places else {
                continue;
            };
            let taken: (i64,) = statement(
                r#"SELECT count(*) FROM "answer" WHERE "form" = $1 AND EXISTS (
                     SELECT 1 FROM jsonb_array_elements_text("given" -> $2 -> 'picks') AS "one"
                     WHERE "one" = $3)"#,
            )
            .bind(form.id)
            .bind(item.id.clone())
            .bind(option.id.clone())
            .one()?
            .unwrap_or_default();
            let key = format!("{}.{}", item.id, option.id);
            left.insert(key, (i64::from(places) - taken.0).max(0));
        }
    }
    Ok(left)
}

type Faults = Vec<(String, String)>;

fn title_of(item: &Item) -> String {
    item.title.chars().take(80).collect()
}

fn faults(form: &Form, shown: &[&Item], values: &Values) -> Result<Faults> {
    let left = left(form)?;
    let mut faults = Vec::new();
    for item in shown {
        let value = values.get(&item.id).cloned().unwrap_or_default();
        let title = title_of(item);
        if !is_sound(item, &value) || wrong_with(item, &value).is_some() {
            let words = refuse(
                &format!("The answer to “{title}” does not fit. Look at it again."),
                &format!("Die Antwort auf „{title}“ passt nicht. Sieh sie dir noch einmal an."),
            );
            faults.push((item.id.clone(), words.message().to_owned()));
        }
        let is_taken = |pick: &String| left.get(&format!("{}.{pick}", item.id)) == Some(&0);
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

fn check_door(form: &Form, who: &Visitor, sent: &Filled) -> Result<()> {
    if door(form)? != Door::Open {
        return Err(closed());
    }
    if form.rules.names != sent.names {
        return Err(refuse(
            "It changed whether names are kept. Load the page again before you send.",
            "Es hat sich geändert, ob Namen gespeichert werden. Lade die Seite neu, bevor du sendest.",
        ));
    }
    if form.rules.once && has_answered(form, who)? {
        return Err(refuse(
            "You have already answered this form.",
            "Du hast dieses Formular schon ausgefüllt.",
        ));
    }
    Ok(())
}

fn keep_files(answer: Id, names: bool, values: &Values, files: &[Blob]) -> Result<()> {
    let mut number = 0;
    for (item, value) in values {
        for sent in &value.files {
            let Some(file) = files.iter().find(|file| file.id == sent.id) else {
                return Err(refuse(
                    "A file did not arrive. Choose it again.",
                    "Eine Datei ist nicht angekommen. Wähle sie noch einmal.",
                ));
            };
            number += 1;
            file.keep()?;
            AnswerFile::insert(NewAnswerFile {
                answer,
                item: item.clone(),
                name: if names {
                    file.name.clone()
                } else {
                    plain_name(number, &file.name)
                },
                blob: file.id.clone(),
            })?;
        }
    }
    Ok(())
}

fn plain_name(number: u32, name: &str) -> String {
    let ending = name.rsplit_once('.').map(|(_, ending)| ending);
    let is_plain =
        |ending: &&str| ending.len() <= 5 && ending.bytes().all(|b| b.is_ascii_alphanumeric());
    ending
        .filter(is_plain)
        .map_or_else(|| number.to_string(), |ending| format!("{number}.{ending}"))
}

fn without_names(mut values: Values) -> Values {
    let mut number = 0;
    for file in values.values_mut().flat_map(|value| &mut value.files) {
        number += 1;
        file.name = plain_name(number, &file.name);
    }
    values
}

pub fn send(id: Id, sent: Filled, files: &[Blob]) -> Result<pages::Answer> {
    visitor(id)?;
    let form = locked(id)?;
    let (who, _) = visitor(id)?;
    check_door(&form, &who, &sent)?;
    let shown: Vec<&Item> = walk(&form.paper.items, &sent.values)
        .into_iter()
        .flatten()
        .collect();
    let found = faults(&form, &shown, &sent.values)?;
    if !found.is_empty() {
        return Ok(pages::Answer::Invalid(found));
    }
    let is_kept = |item: &&&Item| item.kind.is_asked();
    let asked: Vec<&str> = shown
        .iter()
        .filter(is_kept)
        .map(|item| item.id.as_str())
        .collect();
    let mut values = sent.values;
    values.retain(|id, value| asked.contains(&id.as_str()) && !value.is_empty());
    if acloud::serde_json::to_vec(&values)?.len() > MOST_BYTES {
        return Err(refuse(
            "Your answers are too long. Shorten them.",
            "Deine Antworten sind zu lang. Kürze sie.",
        ));
    }
    let names = form.rules.names;
    let kept = if names {
        values.clone()
    } else {
        without_names(values.clone())
    };
    let answer = Answer::insert(NewAnswer {
        form: id,
        code: Uuid::random().to_string(),
        person: names.then(|| who.person.clone()),
        sent_at: names.then(Timestamp::now),
        changed_at: None,
        given: Json(kept),
    })?;
    keep_files(answer.id, names, &values, files)?;
    if !names && form.rules.once {
        join_crowd(id, &who)?;
    }
    answers_changed(id)?;
    telling::answered(&form, &who.person)?;
    pages::data(&form.rules.thanks)
}
