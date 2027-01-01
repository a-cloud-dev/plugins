use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::apart::dismissed;
use crate::books::Books;
use crate::merge::MOST_MERGED;
use crate::text::{fold, id_list};

const MOST_WITH_KEY: usize = 6;
const SHORT_NAME: usize = 3;
const TITLES: [&str; 8] = ["dr", "prof", "mr", "mrs", "ms", "herr", "frau", "sir"];

pub struct Likely {
    pub ids: Vec<Id>,
    pub sure: bool,
}

struct Shared {
    by_mail: bool,
    ids: Vec<Id>,
}

fn writable(books: &Books) -> Vec<i64> {
    let own = books.all.iter().filter(|book| book.can_write());
    own.flat_map(|book| book.scopes()).collect()
}

fn shared(joined: &str) -> Vec<Shared> {
    let groups = joined.split(';').filter_map(|group| group.split_once(':'));
    let read = |(kind, ids): (&str, &str)| {
        let mut ids: Vec<Id> = ids.split(',').filter_map(|id| id.parse().ok()).collect();
        ids.sort_unstable();
        Shared {
            by_mail: kind == "e",
            ids,
        }
    };
    groups.map(read).collect()
}

fn with_one_key(scopes: &[i64]) -> Result<Vec<Shared>> {
    let row: Option<(String, Json<Vec<String>>)> = statement(
        "SELECT coalesce(string_agg(left(key, 1) || ':' || a || ',' || b, ';') FILTER (WHERE n = 2), ''),
           coalesce(jsonb_agg(key) FILTER (WHERE n > 2), '[]')
         FROM (SELECT key, min(card) a, max(card) b, count(*) n FROM card_key
           WHERE twin AND scope = ANY(cast(cast($1 AS text) AS bigint[]))
           GROUP BY key HAVING count(*) BETWEEN 2 AND $2 ORDER BY key LIMIT 5000) found",
    )
    .bind(id_list(scopes))
    .bind(i64::try_from(MOST_WITH_KEY)?)
    .one()?;
    let (pairs, more) = row.map(|(pairs, more)| (pairs, more.0)).unwrap_or_default();
    let mut found = shared(&pairs);
    if more.is_empty() {
        return Ok(found);
    }
    let row: Option<(String,)> = statement(
        "SELECT coalesce(string_agg(ids, ';'), '')
         FROM (SELECT left(key, 1) || ':' || string_agg(card::text, ',') ids FROM card_key
           WHERE twin AND scope = ANY(cast(cast($1 AS text) AS bigint[]))
             AND key = ANY(ARRAY(SELECT jsonb_array_elements_text($2))) GROUP BY key) found",
    )
    .bind(id_list(scopes))
    .bind(Json(json!(more)))
    .one()?;
    found.extend(shared(&row.map(|(ids,)| ids).unwrap_or_default()));
    Ok(found)
}

pub fn words(name: &str) -> Vec<String> {
    if name.contains('@') || !name.contains(char::is_alphabetic) {
        return Vec::new();
    }
    let plain = fold(name)
        .replace("ae", "a")
        .replace("oe", "o")
        .replace("ue", "u");
    let words = plain.split(|sign: char| !sign.is_alphanumeric());
    words
        .filter(|word| !word.is_empty() && !TITLES.contains(word))
        .map(str::to_owned)
        .collect()
}

fn is_same_word(a: &str, b: &str) -> bool {
    let (short, long) = if a.len() < b.len() { (a, b) } else { (b, a) };
    let count = short.chars().count();
    short == long || ((count == 1 || count >= SHORT_NAME) && long.starts_with(short))
}

pub fn may_be_one(a: &[String], b: &[String]) -> bool {
    let (few, many) = if a.len() < b.len() { (a, b) } else { (b, a) };
    few.iter()
        .all(|word| many.iter().any(|other| is_same_word(word, other)))
}

type NameRows = (Json<Vec<(Id, String)>>,);

fn names(found: &[Shared]) -> Result<BTreeMap<Id, Vec<String>>> {
    let ids: BTreeSet<Id> = found.iter().flat_map(|one| one.ids.clone()).collect();
    let ids: Vec<Id> = ids.into_iter().collect();
    let row: Option<NameRows> = statement(
        "SELECT coalesce(jsonb_agg(jsonb_build_array(id, left(name, 200))), '[]') FROM card
         WHERE id = ANY(cast(cast($1 AS text) AS bigint[]))",
    )
    .bind(id_list(&ids))
    .one()?;
    let rows = row.map(|(rows,)| rows.0).unwrap_or_default();
    Ok(rows
        .into_iter()
        .map(|(id, name)| (id, words(&name)))
        .collect())
}

struct Joining {
    names: BTreeMap<Id, Vec<String>>,
    dismissed: BTreeSet<(Id, Id)>,
    group_of: BTreeMap<Id, Id>,
    groups: BTreeMap<Id, Vec<Id>>,
}

impl Joining {
    fn is_one(&self, a: Id, b: Id) -> bool {
        let name = |id: Id| self.names.get(&id).map(Vec::as_slice).unwrap_or_default();
        may_be_one(name(a), name(b))
    }

    fn join(&mut self, a: Id, b: Id, needs_name: bool) {
        let (one, other) = (self.root(a), self.root(b));
        if one == other {
            return;
        }
        let (some, more) = (&self.groups[&one], &self.groups[&other]);
        let is_apart = some.iter().any(|a| {
            more.iter().any(|b| {
                self.dismissed.contains(&(*a.min(b), *a.max(b)))
                    || (needs_name && !self.is_one(*a, *b))
            })
        });
        if is_apart || some.len() + more.len() > MOST_MERGED {
            return;
        }
        let moved = self.groups.remove(&other).unwrap_or_default();
        moved.iter().for_each(|id| {
            self.group_of.insert(*id, one);
        });
        self.groups.entry(one).or_default().extend(moved);
    }

    fn root(&mut self, id: Id) -> Id {
        let root = *self.group_of.entry(id).or_insert(id);
        self.groups.entry(root).or_insert_with(|| vec![id]);
        root
    }

    fn join_all(&mut self, found: &[Shared], needs_name: bool) {
        for Shared { ids, .. } in found.iter().filter(|one| needs_name || one.by_mail) {
            for (at, a) in ids.iter().enumerate() {
                for b in &ids[at + 1..] {
                    self.join(*a, *b, needs_name);
                }
            }
        }
    }

    fn likely(self) -> Vec<Likely> {
        let several = self.groups.values().filter(|ids| ids.len() > 1);
        let read = |ids: &Vec<Id>| {
            let mut ids = ids.clone();
            ids.sort_unstable();
            let is_sure = |(at, a): (usize, &Id)| ids[at + 1..].iter().all(|b| self.is_one(*a, *b));
            let sure = ids.iter().enumerate().all(is_sure);
            Likely { ids, sure }
        };
        let mut found: Vec<Likely> = several.map(read).collect();
        found.sort_by_key(|one| (!one.sure, one.ids[0]));
        found
    }
}

fn pairs(dismissed: &BTreeSet<String>) -> BTreeSet<(Id, Id)> {
    let read = |pair: &String| {
        let (a, b) = pair.split_once('-')?;
        Some((a.parse().ok()?, b.parse().ok()?))
    };
    dismissed.iter().filter_map(read).collect()
}

pub fn find(books: &Books, person: &str) -> Result<Vec<Likely>> {
    let found = with_one_key(&writable(books))?;
    let mut joining = Joining {
        names: names(&found)?,
        dismissed: pairs(&dismissed(person)?),
        group_of: BTreeMap::new(),
        groups: BTreeMap::new(),
    };
    joining.join_all(&found, true);
    joining.join_all(&found, false);
    Ok(joining.likely())
}

#[cfg(test)]
mod tests {
    use super::{may_be_one, words};

    #[test]
    fn names_of_one_person_are_told_from_names_of_two() {
        let same = |a: &str, b: &str| may_be_one(&words(a), &words(b));
        for (a, b) in [
            ("Ida Lund", "I. Lund"),
            ("Ida Lund", "Lund, Ida"),
            ("Ida Lund", "Ida"),
            ("Dr. Ida Lund", "Ida Marie Lund"),
            ("Alex Berg", "Alexander Berg"),
            ("Jürgen Müller", "Juergen Mueller"),
            ("0151 1234567", "Ida Lund"),
            ("ida@example.org", "Ida Lund"),
        ] {
            assert!(same(a, b), "{a} and {b}");
        }
        for (a, b) in [
            ("Ada Berg", "Ben Berg"),
            ("Anna Berg", "Anna Kohl"),
            ("Harbour Ltd", "Ada Berg"),
            ("Ida", "Ben"),
            ("Jo Lund", "Joan Berg"),
        ] {
            assert!(!same(a, b), "{a} and {b}");
        }
    }
}
