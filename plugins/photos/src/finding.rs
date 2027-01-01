use acloud::db::statement;
use acloud::pages::Answer;
use acloud::prelude::*;

use crate::asking::{Asked, tokens};
use crate::fold::fold;
use crate::sources::{self, Lost, Reach};
use crate::{albums, days, people, timeline};

const MOST_HITS: usize = 6;
const MOST_GROUPS: i64 = 500;

#[data]
pub struct Hint {
    pub kind: String,
    pub label: String,
    pub path: String,
    pub words: String,
    pub count: i64,
}

fn begins(name: &str, text: &str) -> bool {
    fold(name)
        .split(|sign: char| !sign.is_alphanumeric())
        .any(|word| word.starts_with(text))
}

pub fn asked(words: &str, reach: &Reach) -> Result<Asked> {
    let known = people::known()?;
    let is_name = |word: &str| {
        let mut names = known.iter().flat_map(|one| tokens(&one.name));
        names.any(|name| name == word)
    };
    let mut asked = Asked::of(words, days::today()?, is_name);
    for term in &mut asked.terms {
        let people = known.iter().filter(|one| begins(&one.name, &term.text));
        term.people = people.map(|one| one.id).collect();
        let places = reach.open.iter();
        let sources = places.filter(|place| begins(&place.name, &term.text));
        term.sources = sources.map(|place| place.id).collect();
    }
    asked.settle();
    Ok(asked)
}

pub fn screen(words: &str, seen: &str) -> Result<Answer> {
    if tokens(words).is_empty() {
        return Ok(acloud::pages::redirect("/"));
    }
    timeline::found(words, seen)
}

pub fn address(words: &str) -> String {
    let mut address = "/search?q=".to_owned();
    for byte in words.bytes() {
        if byte.is_ascii_alphanumeric() {
            address.push(char::from(byte));
        } else {
            address.push('%');
            address.push_str(&format!("{byte:02X}"));
        }
    }
    address
}

type Group = (String, String, String, i64, String);

fn groups(lost: &Lost) -> Result<Vec<Group>> {
    statement(
        r#"SELECT "camera", "place", "place_de", count(*) AS "many", min("file") FROM "photo"
           WHERE "person" = $1 AND "gone" IS NULL AND "id" NOT IN (SELECT cast(jsonb_array_elements_text($2 -> 'photos') AS bigint))
             AND ("camera" <> '' OR "place" <> '')
             AND (jsonb_array_length($2 -> 'sources') = 0 OR EXISTS (
                 SELECT 1 FROM "within" WHERE "within"."photo" = "photo"."id"
                 AND "within"."source" NOT IN (
                     SELECT cast(jsonb_array_elements_text($2 -> 'sources') AS bigint))))
           GROUP BY "camera", "place", "place_de" ORDER BY "many" DESC LIMIT $3"#,
    )
    .bind(me()?.id)
    .bind(Json(lost.clone()))
    .bind(MOST_GROUPS)
    .rows()
}

fn town(place: &str) -> &str {
    place.split(',').next().unwrap_or_default()
}

fn gather(hints: &mut Vec<Hint>, kind: &str, label: &str, count: i64) {
    match hints.iter_mut().find(|hint| hint.label == label) {
        Some(hint) => hint.count += count,
        None => hints.push(Hint {
            kind: kind.to_owned(),
            label: label.to_owned(),
            path: String::new(),
            words: label.to_owned(),
            count,
        }),
    }
}

fn led(kind: &str, label: &str, path: String) -> Hint {
    Hint {
        kind: kind.to_owned(),
        label: label.to_owned(),
        path,
        words: String::new(),
        count: 0,
    }
}

pub fn hints(words: &str, german: bool) -> Result<Vec<Hint>> {
    let text = fold(words.trim());
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let (groups, reach) = sources::checked(|reach| {
        let groups = groups(&reach.lost)?;
        let files = groups.iter().map(|group| group.4.clone()).collect();
        Ok((groups, files))
    })?;
    let mut hints: Vec<Hint> = Vec::new();
    let has = |name: &str| fold(name).starts_with(&text) || begins(name, &text);
    for one in people::known()?.iter().filter(|one| has(&one.name)) {
        hints.push(led("person", &one.name, format!("/people/{}", one.id)));
    }
    for album in albums::all()?.iter().filter(|album| has(&album.name)) {
        hints.push(led("album", &album.name, format!("/albums/{}", album.id)));
    }
    for place in reach.open.iter().filter(|place| has(&place.name)) {
        hints.push(led("folder", &place.name, format!("/folders/{}", place.id)));
    }
    let (mut towns, mut cameras) = (Vec::new(), Vec::new());
    for (camera, place, place_de, count, _) in groups {
        if has(&place) || has(&place_de) {
            let name = if german { &place_de } else { &place };
            gather(&mut towns, "place", town(name), count);
        }
        if has(&camera) {
            gather(&mut cameras, "camera", &camera, count);
        }
    }
    hints.extend(towns);
    hints.extend(cameras);
    hints.truncate(MOST_HITS);
    Ok(hints)
}

#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data};
    use acloud::prelude::*;

    use crate::sight::Seen;

    #[data]
    struct Words {
        q: String,
        w: Option<String>,
    }

    #[data]
    struct Begun {
        words: String,
        german: bool,
    }

    #[get("/search", read_only)]
    fn search(words: Query<Words>) -> Result<Answer> {
        let Words { q, w } = words.0;
        Seen { w }.on(super::address(&q), |view| super::screen(&q, view))
    }

    #[post("/hints", read_only)]
    fn hints(begun: Json<Begun>) -> Result<Answer> {
        data(&super::hints(&begun.words, begun.german)?)
    }
}
