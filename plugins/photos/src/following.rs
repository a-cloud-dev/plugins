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
        return indexing::forget(file);
    }
    let known = statement(
        r#"UPDATE "photo" SET "name" = $2, "title" = $6, "size" = $3, "due" = $4,
                  "tries" = CASE WHEN "version" = $5 THEN "tries" ELSE 0 END,
                  "state" = CASE WHEN "version" = $5 THEN "state" ELSE 'new' END,
                  "version" = $5, "gone" = NULL
           WHERE "file" = $1"#,
    )
    .bind(file.clone())
    .bind(entry.name.clone())
    .bind(i64::try_from(entry.size).unwrap_or(i64::MAX))
    .bind(Timestamp::now())
    .bind(entry.version)
    .bind(fold(&entry.name))
    .execute()?;
    if known > 0 {
        look_again_around(file)
    } else {
        sources::walk_all_again()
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
    let files: Vec<String> = rows.into_iter().map(|(file,)| file).collect();
    let open: Vec<String> = open::still(None, &files)?.into_iter().collect();
    if open.is_empty() {
        return Ok(());
    }
    statement(
        r#"UPDATE "photo" SET "gone" = NULL WHERE "person" = $1
           AND "file" IN (SELECT jsonb_array_elements_text($2))"#,
    )
    .bind(person.to_owned())
    .bind(Json(open))
    .execute()?;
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
            look_again_around(file)?;
            indexing::hide(file)?;
            tell_owners(file)
        }
        Node::Folder(folder) => sources::withdrawn(folder),
    }
}

fn tell_owners(file: &str) -> Result<()> {
    let people: Vec<(String,)> =
        statement(r#"SELECT DISTINCT "person" FROM "photo" WHERE "file" = $1"#)
            .bind(file.to_owned())
            .rows()?;
    let people = people.iter();
    let screens: Vec<Subject> = people.flat_map(|(id,)| screens(id)).collect();
    acloud::live::changed_all(&screens)
}

fn look_again_around(file: &str) -> Result<()> {
    statement(
        r#"UPDATE "source" SET "again" = $1 WHERE "again" IS NULL AND "id" IN (
               SELECT "within"."source" FROM "within"
               JOIN "photo" ON "photo"."id" = "within"."photo" WHERE "photo"."file" = $2)"#,
    )
    .bind(Timestamp::now())
    .bind(file.to_owned())
    .execute()?;
    Ok(())
}
