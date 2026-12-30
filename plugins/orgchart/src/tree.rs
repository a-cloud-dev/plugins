use std::collections::{HashMap, HashSet};

use acloud::db;
use acloud::prelude::*;

const AT_ONCE: i64 = 5000;
const LINKS: &str = r#"SELECT "id", "lead" FROM "seat"
    WHERE "chart" = $1 AND "gone" = false AND "id" > $2 ORDER BY "id" LIMIT $3"#;

pub type Leads = HashMap<i64, Option<i64>>;

pub fn leads(chart: Id) -> Result<Leads> {
    let mut found = Leads::new();
    let mut after = Id::from(0);
    loop {
        let rows: Vec<(Id, Option<Id>)> = db::statement(LINKS)
            .bind(chart)
            .bind(after)
            .bind(AT_ONCE)
            .rows()?;
        let is_last = (rows.len() as i64) < AT_ONCE;
        for (id, lead) in rows {
            after = id;
            found.insert(id.get(), lead.map(Id::get));
        }
        if is_last {
            return Ok(found);
        }
    }
}

pub fn in_circles(leads: &Leads, asked: impl IntoIterator<Item = i64>) -> HashSet<i64> {
    let mut safe: HashSet<i64> = HashSet::new();
    let mut circles = HashSet::new();
    for start in asked {
        let mut way = Vec::new();
        let mut on_way = HashSet::new();
        let mut at = Some(start);
        while let Some(seat) = at {
            if safe.contains(&seat) || circles.contains(&seat) {
                break;
            }
            if !on_way.insert(seat) {
                let first = way.iter().position(|one| *one == seat).unwrap_or(0);
                circles.extend(way.split_off(first));
                break;
            }
            way.push(seat);
            at = leads.get(&seat).copied().flatten();
        }
        safe.extend(way);
    }
    circles
}

pub fn below(leads: &Leads, seat: i64) -> HashSet<i64> {
    let mut teams: HashMap<i64, Vec<i64>> = HashMap::new();
    for (id, lead) in leads {
        if let Some(lead) = lead {
            teams.entry(*lead).or_default().push(*id);
        }
    }
    let mut found = HashSet::new();
    let mut open = vec![seat];
    while let Some(at) = open.pop() {
        for one in teams.get(&at).into_iter().flatten() {
            if found.insert(*one) {
                open.push(*one);
            }
        }
    }
    found
}
