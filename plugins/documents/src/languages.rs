use acloud::db::statement;
use acloud::package;
use acloud::prelude::*;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use crate::parts;
use crate::source::PAPERS;

const PIECE: u32 = 700 * 1024;
const FIRST: &str = "deu";

#[derive(Settings)]
struct Options {
    #[setting(default = true)]
    german: bool,
    #[setting(default = false)]
    french: bool,
    #[setting(default = false)]
    italian: bool,
    #[setting(default = false)]
    spanish: bool,
    #[setting(default = false)]
    portuguese: bool,
    #[setting(default = false)]
    dutch: bool,
    #[setting(default = false)]
    polish: bool,
    #[setting(default = false)]
    turkish: bool,
}

pub fn chosen() -> Result<Vec<String>> {
    let options = Options::load()?;
    let all = [
        (options.german, FIRST),
        (options.french, "fra"),
        (options.italian, "ita"),
        (options.spanish, "spa"),
        (options.portuguese, "por"),
        (options.dutch, "nld"),
        (options.polish, "pol"),
        (options.turkish, "tur"),
    ];
    let mut chosen: Vec<String> = all
        .into_iter()
        .filter(|(is_on, _)| *is_on)
        .map(|(_, language)| language.to_owned())
        .collect();
    if chosen.is_empty() {
        chosen.push(FIRST.to_owned());
    }
    Ok(chosen)
}

pub fn piece(language: &str, from: u64) -> Result<String> {
    let model = package::file(&format!("{language}.traineddata"))?;
    Ok(STANDARD.encode(model.read(from, PIECE)?))
}

#[data]
pub struct Outdated {
    pub count: i64,
    pub languages: String,
}

pub fn outdated(person: &str) -> Result<Option<Outdated>> {
    let chosen = chosen()?;
    if chosen == [FIRST] {
        return Ok(None);
    }
    let found = statement(
        r#"SELECT count(*) FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           JOIN "place" p ON p."id" = d."place"
           WHERE d."person" = $1 AND p."person" = $1 AND w."state" = 'done'
             AND EXISTS (SELECT 1 FROM jsonb_array_elements_text($2) AS e
                             WHERE strpos(coalesce(w."languages", $3), e) = 0)
             AND EXISTS (SELECT 1 FROM "sheet" s WHERE s."paper" = w."id" AND s."state" = 'read')"#,
    )
    .bind(person.to_owned())
    .bind(Json(chosen.clone()))
    .bind(FIRST.to_owned())
    .one::<(i64,)>()?;
    let count = found.map_or(0, |(count,)| count);
    Ok((count > 0).then(|| Outdated {
        count,
        languages: chosen.join(" "),
    }))
}

pub fn read_again() -> Result<()> {
    statement(
        r#"WITH "old" AS (
               UPDATE "paper" SET "state" = 'waiting', "due" = $4, "tries" = 0, "told" = 0,
                      "facts" = NULL, "traits" = NULL
               WHERE "state" = 'done'
                 AND EXISTS (SELECT 1 FROM jsonb_array_elements_text($2) AS e
                             WHERE strpos(coalesce("paper"."languages", $3), e) = 0)
                 AND EXISTS (SELECT 1 FROM "sheet" s
                             WHERE s."paper" = "paper"."id" AND s."state" = 'read')
                 AND EXISTS (SELECT 1 FROM "document" d JOIN "place" p ON p."id" = d."place"
                             WHERE d."paper" = "paper"."id" AND d."person" = $1
                               AND p."person" = $1)
               RETURNING "id")
           UPDATE "sheet" SET "state" = 'scan'
           WHERE "state" = 'read' AND "paper" IN (SELECT "id" FROM "old")"#,
    )
    .bind(me()?.id)
    .bind(Json(chosen()?))
    .bind(FIRST.to_owned())
    .bind(Timestamp::now())
    .execute()?;
    parts::tell(PAPERS, "")
}
