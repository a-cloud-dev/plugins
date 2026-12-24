use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::jobs::work::{READ_FILES, READ_LEAVES};
use crate::jobs::{FileWork, LeafWork};
use crate::{document, import, index, office, portable};

const READABLE: [&str; 13] = [
    ".docx",
    ".md",
    ".markdown",
    ".txt",
    ".csv",
    ".html",
    ".htm",
    ".xlsx",
    ".pptx",
    ".odt",
    ".ods",
    ".odp",
    ".pdf",
];
const ENDINGS: &str = r"\.(docx|xlsx|pptx|od[tsp]|pdf|md|markdown|txt|csv|html?)$";
const MOST_BODY: usize = 200_000;
const AT_ONCE: i64 = 20;

#[derive(Table)]
pub struct FileText {
    pub id: Id,
    #[unique]
    pub blob: String,
    pub body: String,
}

#[derive(Table)]
pub struct FileWords {
    pub id: Id,
    #[index]
    pub blob: String,
    #[index]
    pub letter: String,
    pub words: String,
}

pub fn expect(name: &str, blob: &str) -> Result<()> {
    let name = name.to_lowercase();
    if !READABLE.iter().any(|end| name.ends_with(end)) {
        return Ok(());
    }
    READ_FILES.enqueue(&FileWork {
        files: vec![blob.to_owned()],
    })
}

fn body_of(file: &Blob) -> Result<String> {
    if let Some(text) = office::text(file, MOST_BODY)? {
        return Ok(text);
    }
    let Ok(found) = import::read(file) else {
        return Ok(String::new());
    };
    let doc = json!({"type": "doc", "content": found.blocks});
    Ok(document::text_of(&doc))
}

fn hold(blob: &str, body: &str) -> Result<()> {
    let body: String = body.chars().take(MOST_BODY).collect();
    let lines: Vec<Value> = index::by_letters(&body);
    let held = statement("UPDATE file_text SET body = $2 WHERE blob = $1")
        .bind(blob.to_owned())
        .bind(body)
        .execute()?;
    if held == 0 {
        return Ok(());
    }
    statement("DELETE FROM file_words WHERE blob = $1")
        .bind(blob.to_owned())
        .execute()?;
    statement(
        "INSERT INTO file_words (blob, letter, words)
         SELECT $1, row.value ->> 'letter', row.value ->> 'words' FROM jsonb_array_elements($2) AS row",
    )
    .bind(blob.to_owned())
    .bind(Json(json!(lines)))
    .execute()?;
    Ok(())
}

fn held(blob: &str) -> Result<Option<String>> {
    let found = FileText::query()
        .filter(FileText::BLOB.eq(blob.to_owned()))
        .first()?;
    Ok(found.map(|one| one.body))
}

fn learn(file: &Blob) -> Result<()> {
    if held(&file.id)?.is_some() {
        return Ok(());
    }
    FileText::insert(NewFileText {
        blob: file.id.clone(),
        body: String::new(),
    })?;
    if portable::is_one(file) {
        return READ_LEAVES.enqueue(&LeafWork {
            blob: file.id.clone(),
            from: 0,
        });
    }
    acloud::db::save()?;
    hold(&file.id, &body_of(file)?)
}

pub fn read_leaves(work: &LeafWork) -> Result<()> {
    let (Some(mut body), Ok(file)) = (held(&work.blob)?, blobs::get(&work.blob)) else {
        return Ok(());
    };
    let Some(text) = portable::text(&file, work.from)? else {
        return Ok(());
    };
    body.push_str(&text);
    hold(&work.blob, &body)?;
    if body.len() >= MOST_BODY {
        return Ok(());
    }
    READ_LEAVES.enqueue(&LeafWork {
        blob: work.blob.clone(),
        from: work.from + portable::AT_ONCE,
    })
}

pub fn read(files: &[String]) -> Result<()> {
    for id in files {
        if let Ok(file) = blobs::get(id) {
            learn(&file)?;
        }
    }
    Ok(())
}

pub fn read_missing(after: i64) -> Result<Option<i64>> {
    let rows: Vec<(Id, String)> = statement(
        "SELECT a.id, a.blob FROM attachment a
         WHERE a.id > $1 AND lower(a.name) ~ $2 AND NOT EXISTS (SELECT 1 FROM file_text t WHERE t.blob = a.blob)
         ORDER BY a.id LIMIT $3",
    )
    .bind(after)
    .bind(ENDINGS.to_owned())
    .bind(AT_ONCE)
    .rows()?;
    for (_, blob) in &rows {
        READ_FILES.enqueue(&FileWork {
            files: vec![blob.clone()],
        })?;
    }
    Ok(rows.last().map(|(id, _)| id.get()))
}

pub fn forget(files: &[String]) -> Result<()> {
    for delete in [
        "DELETE FROM file_words WHERE blob = ANY(ARRAY(SELECT jsonb_array_elements_text($1)))",
        "DELETE FROM file_text WHERE blob = ANY(ARRAY(SELECT jsonb_array_elements_text($1)))",
    ] {
        statement(delete).bind(Json(json!(files))).execute()?;
    }
    Ok(())
}
