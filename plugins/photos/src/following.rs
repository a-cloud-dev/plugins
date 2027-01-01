use std::time::Duration;

use acloud::db::statement;
use acloud::files::{self, Node};
use acloud::prelude::*;

use crate::fold::fold;
use crate::tables::Photo;
use crate::{WORK, indexing, kinds, open, parts, people, sources, walking};

const JUST_NOW: Duration = Duration::from_secs(60);
const MOST_UNDONE: i64 = 20;

pub fn changed(node: &Node) -> Result<()> {
    follow(node)?;
    parts::tell(WORK, "")
}

fn follow(node: &Node) -> Result<()> {
    let Node::File(file) = node else {
        return sources::walk_all_again();
    };
    let entry = match files::get(file) {
        Ok(entry) => entry,
        Err(error) if walking::is_gone(&error) => return gone(node),
        Err(error) => return Err(error),
    };
    if kinds::media_type(&entry).is_none() {
        indexing::hide(file)?;
        return tell_owners(file);
    }
    let known = owners(file)?;
    let mut open = Vec::new();
    for person in &known {
        if open::is_for(person, file)? {
            open.push(person.clone());
        } else {
            indexing::hide_from(person, file)?;
        }
    }
    statement(
        r#"UPDATE "photo" SET "name" = $2, "title" = $6, "size" = $3, "due" = $4,
                  "tries" = CASE WHEN "version" = $5 THEN "tries" ELSE 0 END,
                  "state" = CASE WHEN "version" = $5 THEN "state" ELSE 'new' END,
                  "version" = $5, "gone" = NULL
           WHERE "file" = $1
             AND "person" IN (SELECT jsonb_array_elements_text($7))"#,
    )
    .bind(file.clone())
    .bind(entry.name.clone())
    .bind(i64::try_from(entry.size).unwrap_or(i64::MAX))
    .bind(Timestamp::now())
    .bind(entry.version)
    .bind(fold(&entry.name))
    .bind(Json(open))
    .execute()?;
    if known.is_empty() {
        sources::walk_all_again()
    } else {
        look_again_around(std::slice::from_ref(file))
    }
}

pub fn check(id: i64) -> Result<()> {
    let person = me()?.id;
    bring_back(&person)?;
    let photo = Photo::query()
        .filter(Photo::ID.eq(id))
        .filter(Photo::PERSON.eq(person))
        .first()?;
    let Some(photo) = photo.filter(|photo| photo.gone.is_none()) else {
        return Ok(());
    };
    match files::get(&photo.file) {
        Err(error) if walking::is_gone(&error) => {
            indexing::hide_one(id)?;
            acloud::live::changed_all(&screens(&photo.person))
        }
        found => found.map(|_| ()),
    }
}

fn bring_back(person: &str) -> Result<()> {
    let rows: Vec<(String,)> = statement(
        r#"SELECT "file" FROM "photo" WHERE "person" = $1 AND "gone" > $2
           ORDER BY "gone" DESC LIMIT $3"#,
    )
    .bind(person.to_owned())
    .bind(Timestamp::now().minus(JUST_NOW))
    .bind(MOST_UNDONE)
    .rows()?;
    if rows.is_empty() {
        return Ok(());
    }
    let mut open = Vec::new();
    for (file,) in rows {
        match files::get(&file) {
            Ok(entry) if kinds::media_type(&entry).is_some() => open.push(file),
            Err(error) if !walking::is_gone(&error) => return Err(error),
            _ => {}
        }
    }
    if open.is_empty() {
        return Ok(());
    }
    statement(
        r#"UPDATE "photo" SET "gone" = NULL WHERE "person" = $1
           AND "file" IN (SELECT jsonb_array_elements_text($2))"#,
    )
    .bind(person.to_owned())
    .bind(Json(open.clone()))
    .execute()?;
    look_again_around(&open)?;
    parts::tell(WORK, "")?;
    acloud::live::changed_all(&screens(person))
}

fn screens(person: &str) -> [Subject; 2] {
    [sources::subject(person), people::subject(person)]
}

pub fn removed(node: &Node) -> Result<()> {
    gone(node)?;
    parts::tell(WORK, "")
}

fn gone(node: &Node) -> Result<()> {
    match node {
        Node::File(file) => {
            look_again_around(std::slice::from_ref(file))?;
            indexing::hide(file)?;
            tell_owners(file)
        }
        Node::Folder(folder) => sources::withdrawn(folder),
    }
}

fn owners(file: &str) -> Result<Vec<String>> {
    let people: Vec<(String,)> =
        statement(r#"SELECT DISTINCT "person" FROM "photo" WHERE "file" = $1"#)
            .bind(file.to_owned())
            .rows()?;
    Ok(people.into_iter().map(|(id,)| id).collect())
}

fn tell_owners(file: &str) -> Result<()> {
    let people = owners(file)?;
    let screens: Vec<Subject> = people.iter().flat_map(|id| screens(id)).collect();
    acloud::live::changed_all(&screens)
}

fn look_again_around(files: &[String]) -> Result<()> {
    statement(
        r#"UPDATE "source" SET "again" = greatest($1, "begun" + interval '1 minute')
           WHERE "again" IS NULL AND "id" IN (
               SELECT "within"."source" FROM "within"
               JOIN "photo" ON "photo"."id" = "within"."photo"
               WHERE "photo"."file" IN (SELECT jsonb_array_elements_text($2)))"#,
    )
    .bind(Timestamp::now())
    .bind(Json(files.to_vec()))
    .execute()?;
    Ok(())
}
