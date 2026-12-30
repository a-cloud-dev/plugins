use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use super::Only;
use super::picking::fitting;
use crate::paper::{Item, Kind, OTHER};
use crate::tables::Form;

const MOST_WORDS: usize = 20;
const MOST_WORDS_IN_ALL: usize = 800;

const COUNTS: &str = fitting!(
    r#"WITH "part" AS (SELECT "key" AS "item", "held"."given" -> "key" AS "said" FROM (SELECT "given""#,
    r#") AS "held", jsonb_array_elements_text($4::jsonb) AS "key"
        WHERE "held"."given" -> "key" IS NOT NULL)
    SELECT "item", 'answered', '', count(*) FROM "part" GROUP BY "item"
    UNION ALL
    SELECT "item", 'pick', "pick", count(*) FROM "part",
        jsonb_array_elements_text("said" -> 'picks') AS "pick" GROUP BY "item", "pick"
    UNION ALL
    SELECT "item", 'pick', "row" ->> 1 || '.' || "pick", count(*) FROM "part",
        jsonb_array_elements($5::jsonb) AS "row",
        jsonb_array_elements_text("said" -> 'lines' -> ("row" ->> 1)) AS "pick"
        WHERE "row" ->> 0 = "item" GROUP BY "item", "row" ->> 1, "pick"
    UNION ALL
    SELECT "item", 'step', "said" ->> 'number', count(*) FROM "part"
        WHERE "said" -> 'number' IS NOT NULL GROUP BY "item", "said" ->> 'number'
    UNION ALL
    SELECT "item", 'pick', 'other', count(*) FROM "part"
        WHERE "said" -> 'other' IS NOT NULL GROUP BY "item""#
);

const NUMBERS: &str = fitting!(
    r#"WITH "part" AS (SELECT "key" AS "item", btrim("held"."given" -> "key" ->> 'text') AS "text"
        FROM (SELECT "given""#,
    r#") AS "held", jsonb_array_elements_text($4::jsonb) AS "key"
        WHERE "held"."given" -> "key" -> 'text' IS NOT NULL),
    "known" AS (SELECT "item", "text", count(*) AS "times",
        CASE WHEN "text" ~ '^-?[0-9]{1,30}([.][0-9]{1,30})?$' THEN "text"::numeric ELSE 0 END AS "number"
        FROM "part" GROUP BY "item", "text"),
    "placed" AS (SELECT *, row_number() OVER (PARTITION BY "item" ORDER BY "number", "text") AS "place",
        (sum("number" * "times") OVER (PARTITION BY "item"))::double precision AS "sum" FROM "known")
    SELECT "item", "text", "times", "sum" FROM "placed" WHERE "place" <= 50 ORDER BY "item", "place""#
);

const WORDS: &str = fitting!(
    r#"WITH "part" AS (SELECT "id", "code", "item", CASE
            WHEN "said" ->> 'other' <> '' THEN "said" ->> 'other'
            WHEN NOT $5::jsonb ? "item" THEN ''
            WHEN "said" -> 'place' IS NOT NULL THEN concat_ws(', ',
                nullif(btrim("said" -> 'place' ->> 'street'), ''),
                nullif(btrim(concat_ws(' ', btrim("said" -> 'place' ->> 'postcode'),
                    btrim("said" -> 'place' ->> 'city'))), ''),
                nullif(btrim("said" -> 'place' ->> 'country'), ''))
            WHEN "said" -> 'files' IS NOT NULL THEN
                (SELECT string_agg("file" ->> 'name', ', ') FROM jsonb_array_elements("said" -> 'files') AS "file")
            ELSE btrim("said" ->> 'text', $8) END AS "words"
        FROM (SELECT "held"."id", "held"."code", "key" AS "item", "held"."given" -> "key" AS "said"
            FROM (SELECT "id", "code", "given""#,
    r#") AS "held", jsonb_array_elements_text($4::jsonb) AS "key"
            WHERE "held"."given" -> "key" IS NOT NULL) AS "one"),
    "known" AS (SELECT "item", "words", count(*) AS "times", row_number() OVER (PARTITION BY "item"
        ORDER BY count(*) DESC, CASE WHEN $6 THEN max("id") END DESC, max("code") DESC) AS "place"
        FROM "part" WHERE "words" <> '' GROUP BY "item", "words")
    SELECT "item", CASE WHEN length("words") > 500 THEN left("words", 500) || '…' ELSE "words" END, "times"
        FROM "known" WHERE "place" <= $7 ORDER BY "item", "place""#
);

#[data]
pub struct Bar {
    pub label: String,
    pub count: u32,
}

#[data]
pub struct Lane {
    pub label: String,
    pub counts: Vec<u32>,
}

#[data]
pub struct Summed {
    pub id: String,
    pub kind: Kind,
    pub title: String,
    pub answered: u32,
    pub average: Option<f64>,
    pub bars: Vec<Bar>,
    pub lanes: Vec<Lane>,
    pub words: Vec<Bar>,
}

#[derive(Default)]
struct Tally {
    answered: u32,
    counts: BTreeMap<String, u32>,
    total: f64,
    numbers: Vec<Bar>,
    words: Vec<Bar>,
}

fn small(count: i64) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

impl Tally {
    fn count(&self, key: &str) -> u32 {
        self.counts.get(key).copied().unwrap_or_default()
    }

    fn bars(&self, item: &Item) -> Vec<Bar> {
        let bar = |label: String, key: &str| Bar {
            label,
            count: self.count(key),
        };
        match item.kind {
            Kind::One | Kind::Many | Kind::Drop => {
                let options = item
                    .options
                    .iter()
                    .map(|one| bar(one.text.clone(), &one.id));
                let is_told = item.other || self.count(OTHER) > 0;
                let other = is_told.then(|| bar(String::new(), OTHER));
                options.chain(other).collect()
            }
            Kind::Scale | Kind::Stars => {
                let low = if item.kind == Kind::Stars {
                    1
                } else {
                    item.low
                };
                let given = || self.counts.keys().filter_map(|key| key.parse().ok());
                let low = given().min().map_or(low, |least: u32| least.min(low));
                let high = given().max().map_or(item.high, |most| most.max(item.high));
                (low..=high)
                    .map(|step| bar(step.to_string(), &step.to_string()))
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    fn lanes(&self, item: &Item) -> Vec<Lane> {
        let lane = |option: &crate::paper::Choice| Lane {
            label: option.text.clone(),
            counts: item
                .rows
                .iter()
                .map(|row| self.count(&format!("{}.{}", row.id, option.id)))
                .collect(),
        };
        if item.kind == Kind::Grid {
            item.options.iter().map(lane).collect()
        } else {
            Vec::new()
        }
    }
}

fn told(form: &Form, item: &Item, tally: &Tally) -> Item {
    let now = form.paper.find(&item.id);
    let key = |id: &str| format!("{}.{id}", item.id);
    let is_grid = item.kind == Kind::Grid;
    let is_said = |id: &str| tally.count(id) > 0;
    let is_row_said = |row: &str| {
        item.options
            .iter()
            .any(|one| is_said(&format!("{row}.{}", one.id)))
    };
    let is_column_said = |id: &str| {
        item.rows
            .iter()
            .any(|row| is_said(&format!("{}.{id}", row.id)))
    };
    let mut whole = item.clone();
    whole.options.retain(|one| {
        let is_there = now.is_some_and(|now| now.option_text(&one.id).is_some());
        let is_gone = !is_there && form.retired.options.contains_key(&key(&one.id));
        !is_gone || is_said(&one.id) || (is_grid && is_column_said(&one.id))
    });
    whole.rows.retain(|row| {
        let is_there = now.is_some_and(|now| now.rows.iter().any(|one| one.id == row.id));
        let is_gone = !is_there && form.retired.rows.contains_key(&key(&row.id));
        !is_gone || is_row_said(&row.id)
    });
    whole
}

fn ids_of(items: &[Item], is_wanted: impl Fn(Kind) -> bool) -> Json<Vec<String>> {
    let wanted = items.iter().filter(|item| is_wanted(item.kind));
    Json(wanted.map(|item| item.id.clone()).collect())
}

fn rows_of(items: &[Item]) -> Json<Vec<(String, String)>> {
    let pair = |item: &Item| {
        let id = item.id.clone();
        let rows = item.rows.clone().into_iter();
        rows.map(move |row| (id.clone(), row.id))
    };
    Json(items.iter().flat_map(pair).collect())
}

fn is_open(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Short | Kind::Long | Kind::Date | Kind::Time | Kind::Address | Kind::File
    )
}

fn tallied(form: &Form, items: &[Item], only: &Only) -> Result<BTreeMap<String, Tally>> {
    let asked = |text| {
        statement(text)
            .bind(form.id)
            .bind(only.item.clone())
            .bind(only.is.clone())
    };
    let mut tallies: BTreeMap<String, Tally> = BTreeMap::new();
    let counts: Vec<(String, String, String, i64)> = asked(COUNTS)
        .bind(ids_of(items, |_| true))
        .bind(rows_of(items))
        .rows()?;
    for (item, sort, key, count) in counts {
        let tally = tallies.entry(item).or_default();
        let count = small(count);
        if sort == "answered" {
            tally.answered = count;
            continue;
        }
        if sort == "step" {
            tally.total += key.parse::<f64>().unwrap_or_default() * f64::from(count);
        }
        tally.counts.insert(key, count);
    }
    let measured = ids_of(items, |kind| kind == Kind::Number);
    if !measured.0.is_empty() {
        let numbers: Vec<(String, String, i64, f64)> = asked(NUMBERS).bind(measured).rows()?;
        for (item, label, count, total) in numbers {
            let tally = tallies.entry(item).or_default();
            tally.total = total;
            let count = small(count);
            tally.numbers.push(Bar { label, count });
        }
    }
    let said = items.iter().filter(|item| is_open(item.kind) || item.other);
    let most = MOST_WORDS
        .min(MOST_WORDS_IN_ALL / said.count().max(1))
        .max(1);
    let words: Vec<(String, String, i64)> = asked(WORDS)
        .bind(ids_of(items, |_| true))
        .bind(ids_of(items, is_open))
        .bind(form.rules.names)
        .bind(i64::try_from(most).unwrap_or(1))
        .bind(" \t\r\n".to_owned())
        .rows()?;
    for (item, label, count) in words {
        let count = small(count);
        let tally = tallies.entry(item).or_default();
        tally.words.push(Bar { label, count });
    }
    Ok(tallies)
}

pub fn of(form: &Form, items: &[Item], only: &Only) -> Result<Vec<Summed>> {
    let mut tallies = tallied(form, items, only)?;
    let summed = |item: &Item| {
        let tally = tallies.remove(&item.id).unwrap_or_default();
        let item = &told(form, item, &tally);
        let is_measured = matches!(item.kind, Kind::Scale | Kind::Stars | Kind::Number);
        let is_told = is_measured && tally.answered > 0;
        let lanes = tally.lanes(item);
        let bars = if item.kind == Kind::Grid {
            item.rows
                .iter()
                .map(|row| Bar {
                    label: row.text.clone(),
                    count: 0,
                })
                .collect()
        } else if item.kind == Kind::Number {
            tally.numbers
        } else {
            tally.bars(item)
        };
        Summed {
            lanes,
            id: item.id.clone(),
            kind: item.kind,
            title: item.title.clone(),
            answered: tally.answered,
            average: is_told.then(|| tally.total / f64::from(tally.answered)),
            bars,
            words: tally.words,
        }
    };
    Ok(items.iter().map(summed).collect())
}
