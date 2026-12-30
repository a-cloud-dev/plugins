pub mod doubles;
pub mod heads;
mod known;
pub mod plan;
pub mod read;

use std::collections::HashSet;

use acloud::blobs::{self, Blob};
use acloud::prelude::*;
use acloud::{directory, pages};

use crate::access::Reach;
use crate::history::{Difference, Room, brief, differences, links};
use crate::language::refuse;
use crate::state::{self, Looks};
use crate::tables::{Import, Joined, NewImport};
use crate::text;
use crate::write::{self, Deed, Wanted};
use doubles::Double;
use plan::{Accounts, Plan, Problem};

const MOST_SHOWN: usize = 200;
const KEPT_HOURS: u64 = 24;

#[data]
pub struct ImportLine {
    pub line: i32,
    pub label: String,
    pub title: String,
    pub differences: Vec<Difference>,
}

#[data]
#[derive(Default)]
pub struct Preview {
    pub id: i64,
    pub name: String,
    pub step: String,
    pub taken: i64,
    pub rows: i64,
    pub added: Vec<ImportLine>,
    pub added_count: i64,
    pub changed: Vec<ImportLine>,
    pub changed_count: i64,
    pub same_count: i64,
    pub doubles: Vec<Double>,
    pub double_count: i64,
    pub problems: Vec<Problem>,
    pub problem_count: i64,
}

fn number(count: usize) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

pub fn take(reach: &Reach) -> Result<Import> {
    reach.require_edit()?;
    let sent = pages::files();
    let file = sent
        .first()
        .ok_or_else(|| refuse("Choose a file first", "Wähle zuerst eine Datei"))?;
    let cells = read::cells(file)?;
    let kept = read::kept(file, &cells)?;
    heads::rows(cells)?;
    Import::insert(NewImport {
        chart: reach.chart.id,
        person: reach.me.id.clone(),
        name: text::cut(&file.name, 200),
        blob: kept.id,
        step: String::new(),
        taken: 0,
        joined: Json(Vec::new()),
        made_at: Timestamp::now(),
    })
}

fn mine(reach: &Reach, id: Id) -> Result<Import> {
    reach.require_edit()?;
    let found = Import::get(id)?;
    if found.chart != reach.chart.id || found.person != reach.me.id {
        return Err(Error::not_found());
    }
    Ok(found)
}

fn accounts(rows: &[heads::Row]) -> Result<Accounts> {
    let asked: Vec<(i32, String)> = rows
        .iter()
        .filter(|row| row.address.contains('@'))
        .map(|row| (row.line, text::key(&row.address)))
        .collect();
    let plain: Vec<&str> = asked.iter().map(|(_, address)| address.as_str()).collect();
    let found = directory::by_address(&plain)?.into_iter();
    let known = asked.iter().zip(found);
    Ok(known
        .filter_map(|((line, _), party)| Some((*line, party?)))
        .filter(|(_, party)| party.kind == directory::PartyKind::User)
        .map(|(line, party)| (line, (party.id, party.name)))
        .collect())
}

struct Read {
    rows: Vec<heads::Row>,
    current: Looks,
    accounts: Accounts,
    plan: Plan,
}

impl Read {
    fn doubles(&self, joined: &[Joined]) -> Vec<Double> {
        doubles::of(
            &self.rows,
            &self.current,
            &self.plan,
            &self.accounts,
            joined,
        )
    }
}

fn planned(reach: &Reach, import: &Import) -> Result<Read> {
    let file: Blob = blobs::get(&import.blob)?;
    let rows = heads::rows(read::cells(&file)?)?;
    let current = state::all(reach.chart.id)?;
    let mut accounts = accounts(&rows)?;
    doubles::join(&rows, &current, &import.joined.0, &mut accounts);
    let plan = plan::make(&rows, &current, &accounts);
    Ok(Read {
        rows,
        current,
        accounts,
        plan,
    })
}

#[data]
pub struct SameInput {
    pub line: Option<i32>,
    pub joined: bool,
}

pub fn same(reach: &Reach, id: Id, input: &SameInput) -> Result<()> {
    let mut import = mine(reach, id)?;
    if !import.step.is_empty() {
        return Err(Error::not_found());
    }
    let is_meant = |line: i32| input.line.is_none_or(|wanted| wanted == line);
    let read = planned(reach, &import)?;
    let doubles = read.doubles(&import.joined.0);
    import.joined.0.retain(|one| !is_meant(one.line));
    if input.joined {
        let mut taken = HashSet::new();
        let meant = doubles.iter().filter(|one| is_meant(one.line));
        let meant = meant.filter(|one| taken.insert((one.seat, text::key(&one.name))));
        let joined = meant.map(|one| Joined {
            line: one.line,
            seat: one.seat,
        });
        import.joined.0.extend(joined);
    }
    import.update().map(drop)
}

fn named(current: &Looks, planned: &Looks) -> Looks {
    let both = planned.iter().filter_map(|(id, look)| {
        let before = current.get(id)?;
        (before != look).then_some([before, look])
    });
    let asked = links(both.flatten()).into_iter();
    let found = asked.filter_map(|id| {
        let look = planned.get(&id).or_else(|| current.get(&id))?;
        Some((id, look.clone()))
    });
    found.collect()
}

fn fitting(lines: Vec<ImportLine>) -> Vec<ImportLine> {
    let mut room = Room::default();
    let short = lines.into_iter().map(|line| ImportLine {
        label: brief(line.label),
        differences: room.take(line.differences),
        ..line
    });
    short.collect()
}

struct Lines {
    added: Vec<ImportLine>,
    added_count: i64,
    changed: Vec<ImportLine>,
    changed_count: i64,
    same_count: i64,
}

impl Lines {
    fn of(current: &Looks, plan: &Plan) -> Self {
        let everyone = named(current, &plan.looks);
        let mut added = Vec::new();
        let mut changed = Vec::new();
        let mut same_count = 0;
        for (seat, look) in &plan.looks {
            let before = current.get(seat);
            if before == Some(look) {
                same_count += 1;
                continue;
            }
            let line = ImportLine {
                line: plan.lines.get(seat).copied().unwrap_or(0),
                label: look.label(),
                title: look.title.clone(),
                differences: before
                    .map_or_else(Vec::new, |before| differences(before, look, &everyone)),
            };
            if before.is_some() {
                &mut changed
            } else {
                &mut added
            }
            .push(line);
        }
        added.sort_by_key(|line| line.line);
        changed.sort_by_key(|line| line.line);
        let (added_count, changed_count) = (number(added.len()), number(changed.len()));
        added.truncate(MOST_SHOWN);
        changed.truncate(MOST_SHOWN);
        let changed = fitting(changed);
        Self {
            added,
            added_count,
            changed,
            changed_count,
            same_count,
        }
    }
}

pub fn preview(reach: &Reach, id: Id) -> Result<Preview> {
    let import = mine(reach, id)?;
    if !import.step.is_empty() {
        return Ok(Preview {
            id: import.id.get(),
            name: import.name,
            step: import.step,
            taken: import.taken,
            ..Preview::default()
        });
    }
    let read = planned(reach, &import)?;
    let mut doubles = read.doubles(&import.joined.0);
    let double_count = number(doubles.len());
    doubles.truncate(MOST_SHOWN);
    let rows = read.rows.len();
    let (current, plan) = (read.current, read.plan);
    let lines = Lines::of(&current, &plan);
    let mut problems = plan.problems;
    let problem_count = number(problems.len());
    problems.sort_by_key(|problem| problem.line);
    problems.truncate(MOST_SHOWN);
    Ok(Preview {
        id: import.id.get(),
        name: import.name,
        rows: number(rows),
        added: lines.added,
        added_count: lines.added_count,
        changed: lines.changed,
        changed_count: lines.changed_count,
        same_count: lines.same_count,
        doubles,
        double_count,
        problems,
        problem_count,
        ..Preview::default()
    })
}

pub fn take_over(reach: &Reach, id: Id) -> Result<String> {
    let mut import = mine(reach, id)?;
    if !import.step.is_empty() {
        return Ok(import.step);
    }
    let Read { current, plan, .. } = planned(reach, &import)?;
    let wanted = plan.looks.into_iter();
    let wanted: Vec<Wanted> = wanted
        .filter(|(seat, look)| current.get(seat) != Some(look))
        .map(|(seat, look)| Wanted { seat, look })
        .collect();
    let taken = number(wanted.len());
    let deed = Deed::mine("imported")?;
    write::put(&reach.chart, &deed, current, wanted)?;
    blobs::release(&import.blob)?;
    import.blob = String::new();
    import.step.clone_from(&deed.step);
    import.taken = taken;
    import.update()?;
    Ok(deed.step)
}

pub fn drop_mine(reach: &Reach, id: Id) -> Result<()> {
    drop_import(&mine(reach, id)?)
}

fn drop_import(import: &Import) -> Result<()> {
    Import::delete(import.id)?;
    if import.blob.is_empty() {
        return Ok(());
    }
    blobs::release(&import.blob)
}

fn drop_where(wanted: impl Fn() -> acloud::db::Select<Import>) -> Result<()> {
    loop {
        let rows = wanted().order_by("id").page(Page::default()).all()?;
        if rows.is_empty() {
            return Ok(());
        }
        rows.iter().try_for_each(drop_import)?;
    }
}

pub fn sweep() -> Result<()> {
    let old = Timestamp::now().minus(std::time::Duration::from_secs(KEPT_HOURS * 3600));
    drop_where(|| Import::query().filter(Import::MADE_AT.lt(old)))
}

pub fn drop_all(chart: Id) -> Result<()> {
    drop_where(|| Import::query().filter(Import::CHART.eq(chart)))
}

pub fn drop_of(person: &str) -> Result<()> {
    drop_where(|| Import::query().filter(Import::PERSON.eq(person.to_owned())))
}
