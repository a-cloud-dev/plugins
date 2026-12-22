use acloud::prelude::*;

use crate::access::{self, Visible};
use crate::issue::rows::{self, IssueRow};
use crate::lookup::Lookup;
use crate::search::{self, run};
use crate::tables::{Gadget, NewGadget};
use crate::{dates, fail, input};

const GADGET_LIMIT: i64 = 20;
const LIST_ROWS: usize = 10;
const BUCKETS: i64 = 12;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct GadgetInput {
    pub title: String,
    pub kind: String,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub group_by: Option<String>,
}

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct GadgetView {
    pub id: i64,
    pub title: String,
    pub kind: String,
    pub query: String,
    pub group_by: Option<String>,
}

#[acloud::data]
pub struct Bucket {
    pub label: String,
    pub count: i64,
}

#[acloud::data]
pub struct GadgetData {
    pub gadget: GadgetView,
    pub total: i64,
    pub issues: Vec<IssueRow>,
    pub buckets: Vec<Bucket>,
    pub error: Option<String>,
}

fn view(g: Gadget) -> GadgetView {
    GadgetView {
        id: g.id.get(),
        title: g.title,
        kind: g.kind,
        query: g.query,
        group_by: g.group_by,
    }
}

pub fn add(input: &GadgetInput) -> Result<GadgetView> {
    let person = access::person();
    let count = Gadget::query()
        .filter(Gadget::USER_ID.eq(person.clone()))
        .count()?;
    if count >= GADGET_LIMIT {
        return Err(fail::invalid(
            "A dashboard holds at most 20 gadgets.",
            "Ein Dashboard hat höchstens 20 Gadgets.",
        ));
    }
    let title = input::name(&input.title, 100)?;
    let group_by = match input.kind.as_str() {
        "list" => None,
        "count" => Some(group(input.group_by.as_deref())?),
        _ => {
            return Err(fail::invalid(
                "Choose list or count.",
                "Bitte Liste oder Zählung wählen.",
            ));
        }
    };
    search::check(&input.query)?;
    let gadget = Gadget::insert(NewGadget {
        user_id: person,
        title,
        kind: input.kind.clone(),
        query: input.query.clone(),
        group_by,
        position: i32::try_from(count).unwrap_or(0),
        created_at: dates::now(),
    })?;
    Ok(view(gadget))
}

fn group(wanted: Option<&str>) -> Result<String> {
    match wanted.unwrap_or("status") {
        word @ ("status" | "priority" | "assignee" | "type") => Ok(word.to_owned()),
        _ => Err(fail::invalid(
            "Group by status, priority, assignee or type.",
            "Bitte nach Status, Priorität, Zuständigen oder Typ gruppieren.",
        )),
    }
}

pub fn remove(id: i64) -> Result<()> {
    let gadget = Gadget::find(Id::from(id))?
        .filter(|g| g.user_id == access::person())
        .ok_or_else(fail::not_found)?;
    Gadget::delete(gadget.id)
}

fn label(row: &IssueRow, group: &str, names: &Lookup) -> String {
    match group {
        "status" => names.status(row.status_id),
        "type" => names.kind(row.type_id),
        "priority" => row.priority.to_string(),
        _ => row.assignee_name.clone().unwrap_or_default(),
    }
}

fn buckets(rows: &[IssueRow], group: &str) -> Result<Vec<Bucket>> {
    let names = Lookup::of(rows)?;
    let mut counts: Vec<Bucket> = Vec::new();
    for row in rows {
        let text = label(row, group, &names);
        match counts.iter_mut().find(|b| b.label == text) {
            Some(bucket) => bucket.count += 1,
            None => counts.push(Bucket {
                label: text,
                count: 1,
            }),
        }
    }
    counts.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.label.cmp(&b.label)));
    counts.truncate(BUCKETS as usize);
    Ok(counts)
}

fn evaluate(gadget: &GadgetView, visible: &Visible) -> Result<(i64, Vec<IssueRow>, Vec<Bucket>)> {
    let limit = if gadget.kind == "list" {
        LIST_ROWS
    } else {
        run::MAX_PAGE
    };
    let mut offset = 0;
    let mut all = Vec::new();
    let total = loop {
        let wanted = run::Wanted {
            query: &gadget.query,
            offset,
            limit,
        };
        let (ids, total) = run::ids(&wanted, visible)?;
        let got = ids.len();
        all.extend(rows::load(&ids)?);
        offset += got;
        if gadget.kind == "list" || got < limit || offset >= 1000 {
            break total;
        }
    };
    match gadget.group_by.as_deref() {
        Some(group) => Ok((total, Vec::new(), buckets(&all, group)?)),
        None => Ok((total, all, Vec::new())),
    }
}

pub fn list() -> Result<Vec<GadgetData>> {
    let visible = Visible::load()?;
    let gadgets = Gadget::query()
        .filter(Gadget::USER_ID.eq(access::person()))
        .order_by("position")
        .order_by("id")
        .all()?;
    let mut data = Vec::new();
    for gadget in gadgets.into_iter().map(view) {
        let (total, issues, buckets, error) = match evaluate(&gadget, &visible) {
            Ok((total, issues, buckets)) => (total, issues, buckets, None),
            Err(error) if error.kind().status() < 500 => {
                (0, Vec::new(), Vec::new(), Some(error.message().to_owned()))
            }
            Err(error) => return Err(error),
        };
        data.push(GadgetData {
            gadget,
            total,
            issues,
            buckets,
            error,
        });
    }
    Ok(data)
}
