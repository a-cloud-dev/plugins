use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::jobs::FileWork;
use crate::jobs::work::READ_FILES;
use crate::{document, import, index, office};

const READABLE: [&str; 12] = [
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
];
const ENDINGS: &str = r"\.(docx|xlsx|pptx|od[tsp]|md|markdown|txt|csv|html?)$";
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
        return Ok(text.chars().take(MOST_BODY).collect());
    }
    let Ok(found) = import::read(file) else {
        return Ok(String::new());
    };
    let doc = json!({"type": "doc", "content": found.blocks});
    let text = document::text_of(&doc);
    Ok(text.chars().take(MOST_BODY).collect())
}

fn learn(file: &Blob) -> Result<()> {
    let is_known = FileText::query()
        .filter(FileText::BLOB.eq(file.id.clone()))
        .count()?
        > 0;
    if is_known {
        return Ok(());
    }
    FileText::insert(NewFileText {
        blob: file.id.clone(),
        body: String::new(),
    })?;
    acloud::db::save()?;
    let body = body_of(file)?;
    let lines: Vec<Value> = index::by_letters(&body);
    statement("UPDATE file_text SET body = $2 WHERE blob = $1")
        .bind(file.id.clone())
        .bind(body)
        .execute()?;
    statement(
        "INSERT INTO file_words (blob, letter, words)
         SELECT $1, row.value ->> 'letter', row.value ->> 'words' FROM jsonb_array_elements($2) AS row",
    )
    .bind(file.id.clone())
    .bind(Json(json!(lines)))
    .execute()?;
    Ok(())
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
    let files: Vec<String> = rows.iter().map(|(_, blob)| blob.clone()).collect();
    read(&files)?;
    Ok(rows.last().map(|(id, _)| id.get()))
}

pub fn forget(files: &[String]) -> Result<()> {
    for delete in [
        "DELETE FROM file_words WHERE blob IN (SELECT jsonb_array_elements_text($1))",
        "DELETE FROM file_text WHERE blob IN (SELECT jsonb_array_elements_text($1))",
    ] {
        statement(delete).bind(Json(json!(files))).execute()?;
    }
    Ok(())
}
