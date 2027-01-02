use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;
use acloud::serde_json::{Map, Value, json};
use acloud::serve::Served;

use super::asked::{Asked, is_on};
use super::filter::Filter;
use super::found::{Found, Wish, found, still_there};
use super::labels::Labels;
use super::{ME, address, answer, change, story};
use crate::address::encoded;
use crate::archive;
use crate::format::media;
use crate::pieces::by_few;
use crate::shelf::{self, Passage, passages};
use crate::source::look;

const USUAL: i64 = 25;
const MOST: i64 = 100;
const MOST_NUMBERS: i64 = 5_000;
const HEAD: i64 = 550;
const MORE: i64 = 2_500;
const LISTED: usize = 2_000;
const FOUND_AT_ONCE: i64 = 500;
const PARTS: usize = 6;

fn moment(time: &str) -> String {
    format!("{time}Z")
}

pub fn shown(one: &Found, labels: &Labels, content: &str, notes: Vec<Value>) -> Value {
    let marked = |id: Option<i64>| id.and_then(|id| labels.mark(id));
    let tags: Vec<i64> = one
        .tags
        .iter()
        .filter_map(|tag| labels.mark(*tag))
        .collect();
    json!({
        "id": one.mark,
        "correspondent": marked(one.sender),
        "document_type": marked(one.kind),
        "storage_path": null,
        "title": one.title(),
        "content": content,
        "tags": tags,
        "created": one.day,
        "created_date": one.day,
        "modified": moment(&one.altered),
        "added": moment(&one.came),
        "deleted_at": one.left.as_deref().map(moment),
        "archive_serial_number": one.archived,
        "original_file_name": one.name,
        "archived_file_name": null,
        "owner": ME,
        "user_can_change": true,
        "is_shared_by_requester": false,
        "notes": notes,
        "custom_fields": [],
        "page_count": one.pages,
        "mime_type": media(&one.name),
        "duplicate_documents": [],
    })
}

fn heads(found: &[Found], long: i64) -> Result<BTreeMap<i64, String>> {
    let papers: Vec<i64> = found.iter().map(|one| one.paper).collect();
    let rows: Vec<(i64, String)> = by_few(&papers, |papers| {
        statement(
        r#"SELECT "paper", left(string_agg(left("text", $2::int), $3 ORDER BY "number"), $2::int)
           FROM "sheet" WHERE "number" < 5
             AND "paper" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)
           GROUP BY "paper""#,
    )
    .bind(Json(papers))
    .bind(long)
    .bind("\n".to_owned())
    .rows()
    })?;
    Ok(rows.into_iter().collect())
}

fn only(shown: Value, fields: Option<&str>) -> Value {
    let (Some(fields), Value::Object(shown)) = (fields, &shown) else {
        return shown;
    };
    let wanted: Vec<&str> = fields.split(',').map(str::trim).collect();
    let kept = shown
        .iter()
        .filter(|(name, _)| wanted.contains(&name.as_str()));
    Value::Object(
        kept.map(|(name, value)| (name.clone(), value.clone()))
            .collect(),
    )
}

fn gathered(person: &str, filter: &Filter, wish: Wish<'_>) -> Result<(Vec<Found>, i64)> {
    let (mut rows, mut total) = (Vec::new(), 0);
    loop {
        let held = i64::try_from(rows.len()).unwrap_or_default();
        let many = (wish.many - held).min(FOUND_AT_ONCE);
        let from = wish.from + held;
        let (more, all) = found(person, filter, Wish { many, from, ..wish })?;
        let is_last = more.len() < usize::try_from(FOUND_AT_ONCE).unwrap_or_default();
        total = total.max(all);
        rows.extend(more);
        if is_last {
            return Ok((rows, total));
        }
    }
}

fn list(person: &str, labels: &Labels, asked: &Asked) -> Result<Response> {
    let filter = Filter::of(person, asked, labels)?;
    let fields = asked.get("fields").filter(|fields| !fields.is_empty());
    let is_numbers = fields == Some("id");
    let most = if is_numbers { MOST_NUMBERS } else { MOST };
    let many = asked.number("page_size").unwrap_or(USUAL).clamp(1, most);
    let page = asked.number("page").unwrap_or(1).clamp(1, 100_000);
    let wish = Wish {
        order: asked
            .get("ordering")
            .filter(|by| !by.is_empty())
            .unwrap_or("-created"),
        many,
        from: (page - 1) * many,
        is_away: false,
    };
    let (rows, total) = gathered(person, &filter, wish)?;
    if rows.is_empty() && page > 1 {
        return Err(Error::not_found());
    }
    let before = rows.len();
    let rows = if is_numbers { rows } else { still_there(rows)? };
    let count = total - i64::try_from(before - rows.len()).unwrap_or_default();
    let is_short = asked.get("truncate_content").and_then(is_on) == Some(true);
    let ids: Vec<i64> = rows.iter().map(|one| one.id).collect();
    let long = if is_short { HEAD } else { MORE };
    let (mut texts, mut noted) = if is_numbers {
        (BTreeMap::new(), BTreeMap::new())
    } else {
        (heads(&rows, long)?, story::listed(&ids, LISTED)?)
    };
    let papers: Vec<i64> = rows.iter().map(|one| one.paper).collect();
    let hits = passages(&papers, &filter.search.words)?;
    let is_searched = !filter.search.words.is_empty();
    let results = rows.iter().enumerate().map(|(rank, one)| {
        let text = texts.remove(&one.paper).unwrap_or_default();
        let noted = noted.remove(&one.id).unwrap_or_default();
        let mut row = only(shown(one, labels, &text, noted), fields);
        if is_searched {
            let hit = hits.iter().find(|(paper, _)| *paper == one.paper);
            let marked = hit.map(|(_, hit)| marked(hit));
            row["__search_hit__"] = json!({
                "score": 1.0,
                "highlights": marked.unwrap_or_default(),
                "rank": wish.from + i64::try_from(rank).unwrap_or_default(),
            });
        }
        row
    });
    let link = |page: i64| {
        Ok::<_, Error>(format!(
            "{}/documents/?{}",
            address()?,
            asked.with("page", page)
        ))
    };
    let next = (page * many < total).then(|| link(page + 1)).transpose()?;
    let previous = (page > 1).then(|| link(page - 1)).transpose()?;
    let results: Vec<Value> = results.collect();
    let listed = json!({ "count": count, "next": next, "previous": previous, "results": results });
    Ok(answer(200, &listed))
}

fn marked(hit: &Passage) -> String {
    let word = format!("<span class=\"match\">{}</span>", safe(&hit.word));
    format!("{}{word}{}", safe(&hit.before), safe(&hit.after))
}

fn safe(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn one(person: &str, labels: &Labels, mark: i64) -> Result<Found> {
    let asked = Asked::of(&format!("id={mark}"));
    let wish = Wish {
        order: "",
        many: 1,
        from: 0,
        is_away: false,
    };
    let (rows, _) = found(person, &Filter::of(person, &asked, labels)?, wish)?;
    let one = still_there(rows)?.into_iter().next();
    one.ok_or_else(Error::not_found)
}

fn content(document: i64) -> Result<String> {
    let mut all = Vec::new();
    let mut from = Some(0);
    for _ in 0..PARTS {
        let Some(at) = from else { break };
        let part = shelf::text(document, at)?;
        all.extend(part.pages.into_iter().map(|page| page.text));
        from = part.more;
    }
    Ok(all.join("\n\n"))
}

pub fn told(one: &Found, labels: &Labels, asked: &Asked) -> Result<Response> {
    let noted = story::noted(&[one.id])?.remove(&one.id).unwrap_or_default();
    let shown = shown(one, labels, &content(one.id)?, noted);
    Ok(answer(200, &only(shown, asked.get("fields"))))
}

fn kept(one: &Found) -> Result<(String, i64)> {
    let kept = statement(r#"SELECT "version", "size" FROM "paper" WHERE "id" = $1"#)
        .bind(one.paper)
        .one::<(String, i64)>()?;
    kept.ok_or_else(Error::not_found)
}

fn file(one: &Found, request: &Served, is_download: bool) -> Result<Response> {
    let blob = files::open(&one.file)?;
    let tag = format!("\"{}\"", kept(one)?.0);
    let mut response = if request.header("if-none-match") == Some(tag.as_str()) {
        Response::empty(304)
    } else {
        Response::blob(blob.id, media(&one.name))
    };
    let way = if is_download { "attachment" } else { "inline" };
    let named = format!("{way}; filename*=UTF-8''{}", encoded(&one.name));
    response
        .headers
        .push(("content-disposition".to_owned(), named));
    response.headers.push(("etag".to_owned(), tag));
    Ok(response)
}

fn metadata(one: &Found, is_german: bool) -> Result<Response> {
    let (version, size) = kept(one)?;
    let told = json!({
        "original_checksum": version,
        "original_size": size,
        "original_mime_type": media(&one.name),
        "media_filename": one.name,
        "has_archive_version": false,
        "original_metadata": [],
        "archive_checksum": null,
        "archive_media_filename": null,
        "original_filename": one.name,
        "archive_size": null,
        "archive_metadata": null,
        "lang": if is_german { "de" } else { "en" },
    });
    Ok(answer(200, &told))
}

type Guessed = (Option<i64>, Option<i64>, Option<Json<Vec<i64>>>);

fn proposed(one: &Found, labels: &Labels) -> Result<Response> {
    let rows: Option<Guessed> = statement(
        r#"SELECT "guessed_sender", "guessed_kind", "guessed_tags" FROM "document" WHERE "id" = $1"#,
    )
    .bind(one.id)
    .one()?;
    let (sender, kind, tags) = rows.unwrap_or_default();
    let marks =
        |ids: Vec<i64>| -> Vec<i64> { ids.into_iter().filter_map(|id| labels.mark(id)).collect() };
    let told = json!({
        "correspondents": marks(sender.into_iter().collect()),
        "document_types": marks(kind.into_iter().collect()),
        "tags": marks(tags.map(|tags| tags.0).unwrap_or_default()),
        "storage_paths": [],
        "dates": [],
    });
    Ok(answer(200, &told))
}

pub fn documents(
    person: &str,
    (rest, is_german): (&[&str], bool),
    request: &Served,
) -> Result<Response> {
    let labels = Labels::of(person, is_german)?;
    let asked = Asked::of(&request.query);
    let is_read = matches!(request.method.as_str(), "GET" | "HEAD");
    if (is_read, rest) == (true, &["next_asn"]) {
        return Ok(answer(200, &json!(archive::following(person)?)));
    }
    let Some((mark, below)) = rest.split_first() else {
        if !is_read {
            return Ok(Response::empty(405));
        }
        look()?;
        return list(person, &labels, &asked);
    };
    let mark = mark.parse().map_err(|_| Error::not_found())?;
    let one = one(person, &labels, mark)?;
    match (request.method.as_str(), below) {
        ("PATCH" | "PUT", []) => {
            let sent: Map<String, Value> = super::asked::body(request)?;
            change::document(person, &labels, &one, &sent)
        }
        ("DELETE", []) => shelf::set_away(&[one.id], true).map(|()| Response::empty(204)),
        (_, ["notes"]) => story::notes(one.id, request),
        (_, _) if !is_read => Ok(Response::empty(405)),
        (_, []) => told(&one, &labels, &asked),
        (_, ["download"]) => file(&one, request, true),
        (_, ["preview"]) => file(&one, request, false),
        (_, ["metadata"]) => metadata(&one, is_german),
        (_, ["suggestions"]) => proposed(&one, &labels),
        (_, ["history"]) => story::history(one.id),
        (_, ["share_links"]) => Ok(answer(200, &json!([]))),
        _ => Err(Error::not_found()),
    }
}
