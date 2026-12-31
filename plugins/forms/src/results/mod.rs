mod excel;
mod export;
mod keeping;
mod pack;
mod picking;
pub mod summary;

use acloud::blobs;
use acloud::db::{self, statement};
use acloud::pages::{self, Presentation};
use acloud::prelude::*;

use crate::answer::{Value, spoken};
use crate::paper::{Item, Kind};
use crate::rights::{self, Held};
use crate::tables::{Answer, AnswerFile, Form};
use crate::views::{Frame, frame};
use crate::{editing, hiding, quiz, telling, turns};

pub use export::Kind as ExportKind;
use picking::Picked;

pub use keeping::{Linked, Place, Wish, connect, follower, leave, refresh, save};

pub fn held(id: Id) -> Result<Held> {
    let held = rights::held(id)?;
    if held.mine.answers {
        Ok(held)
    } else {
        Err(Error::denied())
    }
}

pub fn asked(form: &Form) -> Vec<Item> {
    let retired = form.retired.items.iter();
    let items = form.paper.items.iter().chain(retired);
    let asked = items.filter(|item| item.kind.is_asked());
    asked
        .map(|item| form.retired.whole(item).into_owned())
        .collect()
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
    pub kind: Kind,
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
    pub left: bool,
    pub points: Option<u32>,
    pub of: Option<u32>,
}

#[data]
#[derive(Default)]
pub struct Only {
    #[serde(default)]
    pub item: String,
    #[serde(default)]
    pub is: String,
}

#[data]
#[derive(Default)]
pub struct ResultsInput {
    #[serde(default)]
    pub part: String,
    #[serde(default)]
    pub from: u32,
    #[serde(flatten)]
    pub only: Only,
}

#[acloud::view]
pub struct Answers {
    pub frame: Frame,
    pub part: String,
    pub names: bool,
    pub total: i64,
    pub hidden: i64,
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
            kind: item.kind,
            title: item.title.clone(),
            files: here
                .map(|one| (format!("file-{}", one.code), one.name.clone()))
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
    loop {
        let blobs: Vec<(String,)> = statement(
            r#"DELETE FROM "answer_file" WHERE "id" IN (
                   SELECT "f"."id" FROM "answer_file" AS "f"
                   JOIN "answer" AS "a" ON "a"."id" = "f"."answer" WHERE "a"."form" = $1
                   ORDER BY "f"."id" LIMIT 100)
               RETURNING "blob""#,
        )
        .bind(form)
        .rows()?;
        if blobs.is_empty() {
            return Ok(());
        }
        blobs.iter().try_for_each(|(blob,)| blobs::release(blob))?;
        db::save()?;
    }
}

pub fn answers(id: Id, input: ResultsInput) -> Result<pages::Answer> {
    let held = held(id)?;
    let form = &held.form;
    let items = asked(form);
    let is_list = input.part == "list";
    let (picked, summary) = if is_list {
        (picking::shown(form, &input)?, Vec::new())
    } else {
        let total = picking::count(id, &input.only)?;
        let answers = Vec::new();
        let summary = summary::of(form, &items, &input.only)?;
        (Picked { total, answers }, summary)
    };
    let Picked { total, answers } = picked;
    let files = files_of(&answers)?;
    let names = names_of(answers.iter())?;
    let left = if is_list {
        turns::left(id)?
    } else {
        Vec::new()
    };
    let row = |answer: &Answer| {
        let marks = quiz::marks(form, &answer.given, &answer.by_hand);
        AnswerRow {
            code: answer.code.clone(),
            name: name_of(&names, answer),
            sent_at: answer.sent_at,
            said: said(&items, answer, &files),
            state: answer.state.clone(),
            left: left.contains(&answer.id),
            points: marks.as_ref().map(|marks| marks.got),
            of: marks.as_ref().map(|marks| marks.of),
        }
    };
    let shown = pages::show(&Answers {
        frame: frame(&held)?,
        names: form.rules.names,
        total,
        hidden: hiding::hidden(id)?,
        linked: keeping::linked(form)?,
        tell: telling::mine(id)?,
        from: input.from,
        summary,
        rows: answers.iter().map(row).collect(),
        items: items.clone(),
        item: input.only.item,
        is: input.only.is,
        part: input.part,
    })?;
    let shown = shown.watch(
        Subject::new("results", id),
        &["summary", "rows", "total", "hidden", "linked"],
    );
    Ok(files.iter().fold(shown, |shown, file| {
        shown.kept_file(
            &format!("file-{}", file.code),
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
        .filter(Answer::SHOWN.eq(true))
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

pub fn fits(id: Id, only: &Only) -> Result<()> {
    let form = held(id)?.form;
    export::fits(&form, &asked(&form), only)
}

pub fn exported(id: Id, kind: ExportKind, only: Only) -> Result<pages::Answer> {
    let form = held(id)?.form;
    let made = export::for_download(&form, &asked(&form), kind, &only)?;
    let list = ResultsInput {
        part: "list".to_owned(),
        only,
        from: 0,
    };
    Ok(answers(id, list)?.file("export", &made, Presentation::Download))
}
