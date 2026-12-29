use super::sheet::Sheet;
use crate::tables::NewWebLink;
use crate::{input, web_links};

const LONGEST_NAME: usize = 200;

pub struct File {
    pub name: String,
    pub address: Option<String>,
}

fn one(sheet: &Sheet, cell: &str) -> File {
    let at = match cell.starts_with("http") {
        true => Some(0),
        false => cell.rfind(";http").map(|at| at + 1),
    };
    let (rest, address) = cell.split_at(at.unwrap_or(cell.len()));
    let rest = rest.trim_end_matches([';', ' ']);
    let mut parts = rest.splitn(3, ';');
    let is_dated = parts.next().is_some_and(|day| sheet.days.is_read(day));
    let name = parts.nth(1).filter(|_| is_dated).unwrap_or(rest);
    let name = if name.is_empty() { address } else { name };
    File {
        name: input::within(name.trim(), LONGEST_NAME),
        address: web_links::is_address(address).then(|| address.to_owned()),
    }
}

pub fn read(sheet: &Sheet, row: usize) -> Vec<File> {
    let cells = sheet.all(row, "attachment");
    cells.map(|cell| one(sheet, cell)).collect()
}

pub fn count(sheet: &Sheet, rows: &[usize]) -> usize {
    let rows = rows.iter();
    rows.map(|&row| sheet.all(row, "attachment").count()).sum()
}

impl File {
    pub fn link(self, issue: i64, person: &str, now: i64) -> Option<NewWebLink> {
        Some(NewWebLink {
            issue_id: Some(issue),
            version_id: None,
            project_id: None,
            title: self.name,
            url: self.address?,
            created_by: person.to_owned(),
            created_at: now,
        })
    }
}
