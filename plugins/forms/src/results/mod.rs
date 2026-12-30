mod excel;
mod export;
mod keeping;
mod pack;
pub mod summary;

use acloud::blobs;
use acloud::db::statement;
use acloud::pages::{self, Presentation};
use acloud::prelude::*;

use crate::answer::{Value, spoken};
use crate::language::refuse;
use crate::paper::{Item, OTHER};
use crate::rights::{self, Held};
use crate::tables::{Answer, AnswerFile, Form};
use crate::views::{Frame, frame};
use crate::{editing, quiz, sending, telling};

pub use export::Kind as ExportKind;
pub use keeping::{Linked, Place, Wish, connect, follower, leave, refresh, save};

const AT_ONCE: u32 = 50;
const CHUNK: u32 = 200;
pub const MOST_READ: i64 = 20_000;

pub fn held(id: Id) -> Result<Held> {
    let held = rights::held(id)?;
    if held.mine.answers {
        Ok(held)
    } else {
        Err(Error::denied())
    }
}

fn page(form: &Form, offset: u32, limit: u32) -> Result<Vec<Answer>> {
    let found = Answer::query().filter(Answer::FORM.eq(form.id));
    let order = if form.rules.names { "id" } else { "code" };
    found
        .order_by_desc(order)
        .page(Page { offset, limit })
        .all()
}

fn each(
    form: &Form,
    fits: impl Fn(&Answer) -> bool,
    mut see: impl FnMut(&Answer) -> Result<()>,
) -> Result<()> {
    if sending::count(form.id)? > MOST_READ {
        return Err(refuse(
            "There are more than 20,000 answers. That is too many to add up at once.",
            "Es sind mehr als 20.000 Antworten. Das ist zu viel, um es auf einmal auszuwerten.",
        ));
    }
    let mut from = 0;
    loop {
        let answers = page(form, from, CHUNK)?;
        for answer in answers.iter().filter(|answer| fits(answer)) {
            see(answer)?;
        }
        if answers.len() < CHUNK as usize {
            return Ok(());
        }
        from += CHUNK;
    }
}

pub fn asked(form: &Form) -> Vec<Item> {
    let retired = form.retired.items.iter();
    let items = form.paper.items.iter().chain(retired);
    items.filter(|item| item.kind.is_asked()).cloned().collect()
}

fn names_of<'a>(answers: impl Iterator<Item = &'a Answer>) -> Result<Vec<(String, String)>> {
    let mut ids: Vec<String> = answers.filter_map(|one| one.person.clone()).collect();
    ids.sort_unstable();
    ids.dedup();
    let found = acloud::people(&ids)?;
    Ok(found.into_iter().map(|one| (one.id, one.name)).collect())
}

fn name_of(names: &[(String, String)], answer: &Answer) -> Option<String> {
    let person = answer.person.as_ref()?;
    let found = names.iter().find(|(id, _)| id == person);
    Some(found.map_or_else(String::new, |(_, name)| name.clone()))
}

#[data]
pub struct Said {
    pub item: String,
    pub title: String,
    pub words: String,
    pub files: Vec<(String, String)>,
}

#[data]
pub struct AnswerRow {
    pub code: String,
    pub name: Option<String>,
    pub sent_at: Option<Timestamp>,
    pub said: Vec<Said>,
    pub state: String,
    pub points: Option<u32>,
    pub of: Option<u32>,
}

#[data]
#[derive(Default)]
pub struct ResultsInput {
    #[serde(default)]
    pub part: String,
    #[serde(default)]
    pub from: u32,
    #[serde(default)]
    pub item: String,
    #[serde(default)]
    pub is: String,
}

impl ResultsInput {
    fn fits(&self, answer: &Answer) -> bool {
        if self.item.is_empty() || self.is.is_empty() {
            return true;
        }
        answer.given.get(&self.item).is_some_and(|value| {
            let is_other = self.is == OTHER && value.other.is_some();
            let is_number = value
                .number
                .is_some_and(|number| number.to_string() == self.is);
            is_other || is_number || value.picks.contains(&self.is)
        })
    }
}

#[acloud::view]
pub struct Answers {
    pub frame: Frame,
    pub part: String,
    pub names: bool,
    pub total: i64,
    pub from: u32,
    pub item: String,
    pub is: String,
    pub items: Vec<Item>,
    pub linked: Option<Linked>,
    pub tell: String,
    pub summary: Vec<summary::Summed>,
    pub rows: Vec<AnswerRow>,
}

pub fn said(items: &[Item], answer: &Answer, files: &[AnswerFile]) -> Vec<Said> {
    let words = |item: &Item| {
        let value = answer.given.get(&item.id).cloned().unwrap_or_default();
        let is_here = |file: &&AnswerFile| file.answer == answer.id && file.item == item.id;
        let here = files.iter().filter(is_here);
        Said {
            item: item.id.clone(),
            title: item.title.clone(),
            files: here
                .map(|one| (format!("file-{}", one.id), one.name.clone()))
                .collect(),
            words: words_of(item, &value),
        }
    };
    items.iter().map(words).collect()
}

pub fn words_of(item: &Item, value: &Value) -> String {
    spoken(item, value)
}

pub fn files_of(answers: &[Answer]) -> Result<Vec<AnswerFile>> {
    let ids: Vec<Id> = answers.iter().map(|answer| answer.id).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    AnswerFile::query()
        .filter(AnswerFile::ANSWER.is_in(ids))
        .all()
}

pub fn drop_files(form: Id) -> Result<()> {
    let blobs: Vec<(String,)> = statement(
        r#"SELECT "f"."blob" FROM "answer_file" AS "f"
           JOIN "answer" AS "a" ON "a"."id" = "f"."answer" WHERE "a"."form" = $1"#,
    )
    .bind(form)
    .rows()?;
    blobs.iter().try_for_each(|(blob,)| blobs::release(blob))
}

struct Picked {
    total: i64,
    answers: Vec<Answer>,
}

fn picked(form: &Form, input: &ResultsInput) -> Result<Picked> {
    if input.item.is_empty() || input.is.is_empty() {
        return Ok(Picked {
            total: sending::count(form.id)?,
            answers: page(form, input.from, AT_ONCE)?,
        });
    }
    let shown = i64::from(input.from)..i64::from(input.from + AT_ONCE);
    let (mut total, mut answers) = (0, Vec::new());
    each(
        form,
        |answer| input.fits(answer),
        |answer| {
            if shown.contains(&total) {
                answers.push(answer.clone());
            }
            total += 1;
            Ok(())
        },
    )?;
    Ok(Picked { total, answers })
}

pub fn answers(id: Id, input: ResultsInput) -> Result<pages::Answer> {
    let held = held(id)?;
    let form = &held.form;
    let items = asked(form);
    let is_list = input.part == "list";
    let (picked, summary) = if is_list {
        (picked(form, &input)?, Vec::new())
    } else {
        let total = sending::count(id)?;
        let answers = Vec::new();
        let summary = summary::of(form, &items, |answer| input.fits(answer))?;
        (Picked { total, answers }, summary)
    };
    let Picked { total, answers } = picked;
    let files = files_of(&answers)?;
    let names = names_of(answers.iter())?;
    let row = |answer: &Answer| {
        let marks = quiz::marks(form, &answer.given, &answer.by_hand);
        AnswerRow {
            code: answer.code.clone(),
            name: name_of(&names, answer),
            sent_at: answer.sent_at,
            said: said(&items, answer, &files),
            state: answer.state.clone(),
            points: marks.as_ref().map(|marks| marks.got),
            of: marks.as_ref().map(|marks| marks.of),
        }
    };
    let shown = pages::show(&Answers {
        frame: frame(&held)?,
        names: form.rules.names,
        total,
        linked: keeping::linked(form)?,
        tell: telling::mine(id)?,
        from: input.from,
        summary,
        rows: answers.iter().map(row).collect(),
        items: items.clone(),
        item: input.item,
        is: input.is,
        part: input.part,
    })?;
    let shown = shown.watch(
        Subject::new("results", id),
        &["summary", "rows", "total", "linked"],
    );
    Ok(files.iter().fold(shown, |shown, file| {
        shown.kept_file(
            &format!("file-{}", file.id),
            &file.blob,
            Presentation::Download,
        )
    }))
}

pub fn remove(id: Id, code: &str) -> Result<()> {
    held(id)?;
    rights::to_edit(id)?;
    editing::locked(id)?;
    let found = Answer::query()
        .filter(Answer::FORM.eq(id))
        .filter(Answer::CODE.eq(code.to_owned()))
        .first()?;
    let Some(answer) = found else {
        return Err(Error::not_found());
    };
    for file in AnswerFile::query()
        .filter(AnswerFile::ANSWER.eq(answer.id))
        .all()?
    {
        blobs::release(&file.blob)?;
    }
    Answer::delete(answer.id)?;
    editing::answers_changed(id)
}

pub fn exported(id: Id, kind: ExportKind) -> Result<pages::Answer> {
    let form = held(id)?.form;
    let made = export::for_download(&form, &asked(&form), kind)?;
    let list = ResultsInput {
        part: "list".to_owned(),
        ..ResultsInput::default()
    };
    Ok(answers(id, list)?.file("export", &made, Presentation::Download))
}
