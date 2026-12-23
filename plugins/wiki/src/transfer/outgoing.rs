use std::collections::{BTreeMap, BTreeSet};

use acloud::blobs;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::pack::{Pack, Piece, join};
use super::paths::{encoded, free_name, name_for};
use super::survey::Found;
use super::{ResultFile, insert_items};
use crate::access::{Access, Role};
use crate::document::{UPLOAD, page_id_of};
use crate::markup::escape;
use crate::tables::{Attachment, Transfer, WikiPage};
use crate::{attachments, content, html, markdown};

const ROWS: i64 = 5000;
const PACK_AT_ONCE: i64 = 25;
const ONE_PIECE: u64 = 32 * 1024 * 1024;
const ONE_FILE: u64 = 200 * 1024 * 1024;
const TEXT_AT_ONCE: usize = 1024 * 1024;

type Row = (Id, Option<Id>, String);

struct Item {
    id: Id,
    page: Id,
    place: String,
    packed: usize,
}

pub fn step(access: &Access, transfer: &mut Transfer) -> Result<()> {
    match transfer.state.as_str() {
        "gathering" => gather(access, transfer),
        "packing" => pack(access, transfer),
        _ => finish(transfer),
    }
}

fn end_of(form: &str) -> &'static str {
    if form == "html" { "html" } else { "md" }
}

fn rows(access: &Access, transfer: &Transfer) -> Result<Vec<Row>> {
    let mut all: Vec<Row> = Vec::new();
    loop {
        let some: Vec<Row> = access
            .ask(crate::visible_with!(
                "tree AS (
                     SELECT id, ARRAY[position, id] AS path FROM wiki_page
                     WHERE space = $5 AND state = 'current' AND CASE WHEN $6::bigint IS NULL THEN parent IS NULL ELSE id = $6 END
                     UNION ALL
                     SELECT c.id, tree.path || ARRAY[c.position, c.id]
                     FROM wiki_page c JOIN tree ON c.parent = tree.id WHERE c.state = 'current')
                 SELECT p.id, p.parent, p.title FROM tree JOIN wiki_page p ON p.id = tree.id
                 WHERE p.published IS NOT NULL AND ",
                crate::may_see!(),
                " ORDER BY tree.path LIMIT $7 OFFSET $8"
            ))
            .bind(transfer.space)
            .bind(transfer.work.0.page)
            .bind(ROWS)
            .bind(i64::try_from(all.len())?)
            .rows()?;
        let count = some.len();
        all.extend(some);
        if (count as i64) < ROWS {
            return Ok(all);
        }
    }
}

fn named(rows: Vec<Row>) -> (Vec<Found>, Vec<Id>) {
    let mut places: BTreeMap<i64, String> = BTreeMap::new();
    let mut taken = BTreeSet::from(["index".to_owned(), "files".to_owned()]);
    let mut found = Vec::with_capacity(rows.len());
    let mut pages = Vec::with_capacity(rows.len());
    for (id, parent, title) in rows {
        let parent = parent.and_then(|parent| places.get(&parent.get()).cloned());
        let name = name_for(&title);
        let wanted = match &parent {
            Some(parent) => format!("{parent}/{name}"),
            None => name,
        };
        let place = free_name(wanted, &mut taken);
        places.insert(id.get(), place.clone());
        pages.push(id);
        found.push(Found {
            place,
            parent,
            title,
            source: String::new(),
            more: json!({}),
        });
    }
    (found, pages)
}

fn index(transfer: &Transfer, found: &[Found]) -> String {
    let mut open = 0;
    let mut list = String::new();
    for one in found {
        let depth = one.place.matches('/').count() + 1;
        while open > depth {
            list.push_str("</li></ul>");
            open -= 1;
        }
        if open == depth {
            list.push_str("</li>");
        }
        while open < depth {
            list.push_str("<ul>");
            open += 1;
        }
        let address = encoded(&format!("{}.html", one.place));
        list.push_str(&format!(
            "<li><a href=\"{address}\">{}</a>",
            escape(&one.title)
        ));
    }
    list.push_str(&"</li></ul>".repeat(open));
    let body = format!("<h1>{}</h1>{list}", escape(&transfer.title));
    html::page(&transfer.title, language(transfer), &body)
}

fn language(transfer: &Transfer) -> &'static str {
    if transfer.language.starts_with("de") {
        "de"
    } else {
        "en"
    }
}

fn gather(access: &Access, transfer: &mut Transfer) -> Result<()> {
    let (found, pages) = named(rows(access, transfer)?);
    if found.is_empty() {
        transfer.fail("empty");
        return Ok(());
    }
    insert_items(transfer.id, &found, &pages)?;
    transfer.total = i32::try_from(found.len())?;
    if transfer.form == "html" {
        let mut pack = Pack::new()?;
        pack.text("index.html", &index(transfer, &found))?;
        transfer.work.0.pieces.push(pack.finish()?);
    }
    transfer.enter("packing");
    Ok(())
}

fn beside(from: &str, to: &str) -> String {
    let up = from.matches('/').count();
    let start = if up == 0 {
        "./".to_owned()
    } else {
        "../".repeat(up)
    };
    start + &encoded(to)
}

struct Writer<'a> {
    form: &'a str,
    place: &'a str,
    pages: BTreeMap<i64, String>,
    files: BTreeMap<String, String>,
}

impl Writer<'_> {
    fn relink(&self, node: &mut Value) {
        if node["type"] == "image" {
            let source = node["attrs"]["src"].as_str().unwrap_or_default();
            let path = source
                .strip_prefix(UPLOAD)
                .and_then(|blob| self.files.get(blob));
            if let Some(path) = path {
                node["attrs"]["src"] = json!(beside(self.place, path));
            }
        }
        let marks = node.get_mut("marks").and_then(Value::as_array_mut);
        for mark in marks.into_iter().flatten() {
            let page = mark["attrs"]["href"].as_str().and_then(page_id_of);
            if let Some(place) = page.and_then(|page| self.pages.get(&page)) {
                let path = format!("{place}.{}", end_of(self.form));
                mark["attrs"]["href"] = json!(beside(self.place, &path));
            }
        }
        if let Some(children) = node.get_mut("content").and_then(Value::as_array_mut) {
            children.iter_mut().for_each(|child| self.relink(child));
        }
    }

    fn write(&self, page: &WikiPage, doc: &Value, labels: &[String], language: &str) -> String {
        let files = self.files.values();
        let files: Vec<String> = files.map(|path| beside(self.place, path)).collect();
        if self.form == "markdown" {
            let mut head = String::new();
            let emoji = json!(page.emoji);
            for (name, value, is_empty) in [
                ("emoji", emoji, page.emoji.is_empty()),
                ("labels", json!(labels), labels.is_empty()),
                ("files", json!(files), files.is_empty()),
            ] {
                if !is_empty {
                    head.push_str(&format!("{name}: {value}\n"));
                }
            }
            if !head.is_empty() {
                head = format!("---\n{head}---\n\n");
            }
            return format!("{head}# {}\n\n{}", page.title, markdown::write(doc));
        }
        let named = self.files.values().zip(&files);
        let listed: String = named
            .map(|(path, address)| {
                let name = path.rsplit('/').next().unwrap_or_default();
                format!("<li><a href=\"{address}\">{}</a></li>", escape(name))
            })
            .collect();
        let footer = if listed.is_empty() {
            String::new()
        } else {
            format!("<footer><ul>{listed}</ul></footer>")
        };
        let body = format!(
            "<nav><a href=\"{}\">⌂</a></nav><h1>{} {}</h1><main data-emoji=\"{}\" data-labels=\"{}\">{}</main>{footer}",
            beside(self.place, "index.html"),
            escape(&page.emoji),
            escape(&page.title),
            escape(&page.emoji),
            escape(&labels.join(",")),
            html::write(doc),
        );
        html::page(&page.title, language, &body)
    }
}

fn places_of(transfer: Id, doc: &Value) -> Result<BTreeMap<i64, String>> {
    let links: Vec<i64> = crate::document::extract(doc).links.into_iter().collect();
    if links.is_empty() {
        return Ok(BTreeMap::new());
    }
    let rows: Vec<(Id, String)> = statement(
        "SELECT page, place FROM transfer_item WHERE transfer = $1
         AND page IN (SELECT value::bigint FROM jsonb_array_elements_text($2)) LIMIT 5000",
    )
    .bind(transfer)
    .bind(Json(json!(links)))
    .rows()?;
    Ok(rows
        .into_iter()
        .map(|(page, place)| (page.get(), place))
        .collect())
}

fn paths_of(page: Id, held: &[Attachment]) -> Vec<String> {
    let mut taken = BTreeSet::new();
    let names = held
        .iter()
        .map(|one| free_name(name_for(&one.name), &mut taken));
    names.map(|name| format!("files/{page}/{name}")).collect()
}

fn pack_one(
    access: &Access,
    transfer: &Transfer,
    item: &Item,
    pack: &mut Pack,
) -> Result<Option<usize>> {
    let Ok(found) = access.page(item.page, Role::View) else {
        return Ok(Some(0));
    };
    let page = found.page;
    let held = attachments::of(page.id)?;
    let paths = paths_of(page.id, &held);
    for (at, one) in held.iter().enumerate().skip(item.packed) {
        if pack.size() > ONE_PIECE {
            statement("UPDATE transfer_item SET more = $2 WHERE id = $1")
                .bind(item.id)
                .bind(Json(json!({"packed": at})))
                .execute()?;
            return Ok(None);
        }
        pack.file(&paths[at], &blobs::get(&one.blob)?)?;
    }
    let mut doc = content::published_doc(&page)?.unwrap_or_default();
    let writer = Writer {
        form: &transfer.form,
        place: &item.place,
        pages: places_of(transfer.id, &doc)?,
        files: held.into_iter().map(|one| one.blob).zip(paths).collect(),
    };
    writer.relink(&mut doc);
    let labels: Vec<(String,)> =
        statement("SELECT label FROM page_label WHERE page = $1 ORDER BY label")
            .bind(page.id)
            .rows()?;
    let labels: Vec<String> = labels.into_iter().map(|(label,)| label).collect();
    let text = writer.write(&page, &doc, &labels, language(transfer));
    pack.text(&format!("{}.{}", item.place, end_of(&transfer.form)), &text)?;
    Ok(Some(text.len()))
}

fn pack(access: &Access, transfer: &mut Transfer) -> Result<()> {
    let rows: Vec<(Id, Option<Id>, String, Json<Value>)> = statement(
        "SELECT id, page, place, more FROM transfer_item
         WHERE transfer = $1 AND NOT is_done ORDER BY position LIMIT $2",
    )
    .bind(transfer.id)
    .bind(PACK_AT_ONCE)
    .rows()?;
    if rows.is_empty() {
        transfer.enter("joining");
        return Ok(());
    }
    let mut pack = Pack::new()?;
    let mut done = Vec::new();
    let mut written = 0;
    for (id, page, place, more) in rows {
        let item = Item {
            id,
            page: page.unwrap_or(id),
            place,
            packed: usize::try_from(more.0["packed"].as_u64().unwrap_or(0))?,
        };
        if page.is_some() {
            match pack_one(access, transfer, &item, &mut pack)? {
                Some(size) => written += size,
                None => break,
            }
        }
        done.push(id);
        if pack.size() > ONE_PIECE || written > TEXT_AT_ONCE {
            break;
        }
    }
    statement("UPDATE transfer_item SET is_done = true WHERE id IN (SELECT value::bigint FROM jsonb_array_elements_text($1))")
        .bind(Json(json!(done)))
        .execute()?;
    transfer.done += i32::try_from(done.len())?;
    transfer.work.0.pieces.push(pack.finish()?);
    Ok(())
}

fn finish(transfer: &mut Transfer) -> Result<()> {
    let work = &mut transfer.work.0;
    let left = &work.pieces[work.joined.min(work.pieces.len())..];
    let mut size = 0;
    let some: Vec<Piece> = left
        .iter()
        .take_while(|piece| {
            let is_first = size == 0;
            size += piece.body + piece.directory;
            is_first || size <= ONE_FILE
        })
        .cloned()
        .collect();
    if some.is_empty() {
        transfer.enter("done");
        return Ok(());
    }
    let name = name_for(&transfer.title);
    let is_whole = work.joined == 0 && some.len() == work.pieces.len();
    let name = if is_whole {
        format!("{name}.zip")
    } else {
        format!("{name} {}.zip", work.results.len() + 1)
    };
    let blob = join(&name, &some)?;
    blob.keep()?;
    work.joined += some.len();
    work.results.push(ResultFile {
        blob: blob.id,
        size: blob.size,
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_stand_where_the_tree_has_them() {
        let row = |id: i64, parent: Option<i64>, title: &str| {
            (Id::from(id), parent.map(Id::from), title.to_owned())
        };
        let (found, _) = named(vec![
            row(1, None, "Home"),
            row(2, Some(1), "A/B"),
            row(3, Some(2), "Deep"),
            row(4, Some(1), "a_b"),
            row(5, Some(99), "Index"),
        ]);
        let places: Vec<&str> = found.iter().map(|one| one.place.as_str()).collect();
        assert_eq!(
            places,
            ["Home", "Home/A_B", "Home/A_B/Deep", "Home/a_b 2", "Index 2"]
        );
        assert_eq!(
            beside("Home/A_B/Deep", "Home/a_b 2.md"),
            "../../Home/a_b%202.md"
        );
        assert_eq!(beside("Home", "files/1/x.png"), "./files/1/x.png");
    }
}
