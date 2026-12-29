use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::tables::Preference;

const COLUMNS: [&str; 6] = ["email", "phone", "company", "labels", "city", "birthday"];
const USUAL: [&str; 4] = ["email", "phone", "company", "labels"];

#[data]
#[derive(Clone)]
pub struct Prefs {
    pub sort: String,
    pub columns: Vec<String>,
}

pub fn load(person: &str) -> Result<Prefs> {
    let found = Preference::query()
        .filter(Preference::PERSON.eq(person.to_owned()))
        .first()?;
    Ok(match found {
        Some(found) => Prefs {
            sort: found.sort,
            columns: found.columns.0,
        },
        None => Prefs {
            sort: "first".to_owned(),
            columns: USUAL.map(str::to_owned).to_vec(),
        },
    })
}

pub fn save(person: &str, prefs: &Prefs) -> Result<()> {
    let sort = match prefs.sort.as_str() {
        "last" => "last",
        _ => "first",
    };
    let mut columns: Vec<&str> = Vec::new();
    for wanted in &prefs.columns {
        let known = COLUMNS.into_iter().find(|name| name == wanted);
        columns.extend(known.filter(|name| !columns.contains(name)));
    }
    for text in [
        "INSERT INTO preference (person, sort, columns) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
        "UPDATE preference SET sort = $2, columns = $3 WHERE person = $1",
    ] {
        statement(text)
            .bind(person.to_owned())
            .bind(sort.to_owned())
            .bind(Json(json!(columns)))
            .execute()?;
    }
    Ok(())
}

pub fn forget(person: &str) -> Result<()> {
    for text in [
        "DELETE FROM preference WHERE person = $1",
        "DELETE FROM label WHERE person = $1",
        "DELETE FROM dismissed WHERE person = $1",
        "DELETE FROM hidden WHERE person = $1",
        "UPDATE import SET person = '', made_at = now() - interval '1 year' WHERE person = $1",
        "UPDATE export SET person = '', made_at = now() - interval '1 year' WHERE person = $1",
        "UPDATE change SET person = '' WHERE person = $1",
    ] {
        statement(text).bind(person.to_owned()).execute()?;
    }
    Ok(())
}
