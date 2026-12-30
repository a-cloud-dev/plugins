mod excel;
mod export;
mod pack;
mod summary;

use acloud::blobs;
use acloud::pages::{self, Presentation};
use acloud::prelude::*;

use crate::answer::{Value, spoken};
use crate::language::refuse;
use crate::paper::Item;
use crate::rights::{self, Held};
use crate::tables::{Answer, AnswerFile, Form};
use crate::views::{Frame, frame};
use crate::{editing, sending};

pub use export::Kind as ExportKind;

const AT_ONCE: u32 = 50;
const CHUNK: u32 = 200;
pub const MOST_READ: i64 = 20_000;

fn held(id: Id) -> Result<Held> {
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

fn each(form: &Form, mut see: impl FnMut(&Answer) -> Result<()>) -> Result<()> {
    if sending::count(form.id)? > MOST_READ {
        return Err(refuse(
            "There are more than 20,000 answers. That is too many to add up at once.",
            "Es sind mehr als 20.000 Antworten. Das ist zu viel, um es auf einmal auszuwerten.",
        ));
    }
    let mut from = 0;
    loop {
        let answers = page(form, from, CHUNK)?;
        for answer in &answers {
            see(answer)?;
        }
        if answers.len() < CHUNK as usize {
            return Ok(());
        }
        from += CHUNK;
    }
}

fn asked(form: &Form) -> Vec<Item> {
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
}

#[data]
#[derive(Default)]
pub struct ResultsInput {
    #[serde(default)]
    pub part: String,
    #[serde(default)]
    pub from: u32,
}

#[acloud::view]
pub struct Answers {
    pub frame: Frame,
    pub part: String,
    pub names: bool,
    pub total: i64,
    pub from: u32,
    pub summary: Vec<summary::Summed>,
    pub rows: Vec<AnswerRow>,
}

fn said(items: &[Item], answer: &Answer, files: &[AnswerFile]) -> Vec<Said> {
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

pub fn answers(id: Id, input: ResultsInput) -> Result<pages::Answer> {
    let held = held(id)?;
    let form = &held.form;
    let items = asked(form);
    let is_list = input.part == "list";
    let answers = if is_list {
        page(form, input.from, AT_ONCE)?
    } else {
        Vec::new()
    };
    let mut files = Vec::new();
    if items
        .iter()
        .any(|item| item.kind == crate::paper::Kind::File)
    {
        for answer in &answers {
            files.extend(
                AnswerFile::query()
                    .filter(AnswerFile::ANSWER.eq(answer.id))
                    .all()?,
            );
        }
    }
    let names = names_of(answers.iter())?;
    let row = |answer: &Answer| AnswerRow {
        code: answer.code.clone(),
        name: name_of(&names, answer),
        sent_at: answer.sent_at,
        said: said(&items, answer, &files),
    };
    let shown = pages::show(&Answers {
        frame: frame(&held)?,
        names: form.rules.names,
        total: sending::count(id)?,
        from: input.from,
        summary: if is_list {
            Vec::new()
        } else {
            summary::of(form, &items)?
        },
        rows: answers.iter().map(row).collect(),
        part: input.part,
    })?;
    let shown = shown.watch(Subject::new("results", id), &["summary", "rows", "total"]);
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
    acloud::live::changed(Subject::new("results", id))
}

pub fn exported(id: Id, kind: ExportKind) -> Result<pages::Answer> {
    let form = held(id)?.form;
    let made = export::made(&form, &asked(&form), kind)?;
    let list = ResultsInput {
        part: "list".to_owned(),
        from: 0,
    };
    Ok(answers(id, list)?.file("export", &made, Presentation::Download))
}
