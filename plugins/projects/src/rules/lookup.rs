use acloud::prelude::*;

use super::{Turn, sums};
use crate::access::{self, Level, Visible};
use crate::dates;
use crate::issue::Loaded;
use crate::search::run::{self, Wanted};
use crate::tables::{Issue, Project};

const NOBODY: &str = "";
const LISTED: usize = 20;
const MOST_WORDS: usize = 10;

fn quoted(value: &str) -> String {
    let plain = value.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{plain}\"")
}

fn counted(value: &str) -> String {
    match value.trim() {
        "" => "0".to_owned(),
        value => value.to_owned(),
    }
}

fn open_to_all(project: i64) -> Visible {
    Visible {
        ids: vec![project],
        levels: vec![(project, Level::Viewer)],
        open: Vec::new(),
    }
}

fn found(loaded: &Loaded, query: &str, limit: usize) -> Result<(Vec<i64>, i64)> {
    let wanted = Wanted {
        query,
        offset: 0,
        limit,
    };
    let visible = open_to_all(loaded.project.id.get());
    access::acting_as(NOBODY, || run::ids(&wanted, &visible))
}

fn listed(loaded: &Loaded, query: &str) -> Result<String> {
    let (ids, total) = found(loaded, query, LISTED)?;
    let mut lines = Vec::new();
    for id in &ids {
        let issue = Issue::get(Id::from(*id))?;
        let key = Project::get(Id::from(issue.project_id))?.key;
        lines.push(format!("{key}-{} {}", issue.number, issue.summary));
    }
    let more = total - i64::try_from(ids.len()).unwrap_or_default();
    if more > 0 {
        lines.push(format!("+ {more}"));
    }
    Ok(lines.join("\n"))
}

pub fn split(text: &str) -> Option<(&str, &str)> {
    let mut depth = 0;
    for (at, sign) in text.char_indices() {
        match sign {
            '{' => depth += 1,
            '}' if depth == 0 => return Some((&text[..at], &text[at + 1..])),
            '}' => depth -= 1,
            _ => {}
        }
    }
    None
}

impl Turn<'_> {
    fn shifted(&self, loaded: &Loaded, word: &str) -> Result<Option<String>> {
        let Some(at) = word.find(['+', '-']) else {
            return Ok(None);
        };
        let (base, shift) = (word[..at].trim(), word[at..].replace(' ', ""));
        let days = shift.parse::<i64>().ok().filter(|n| n.abs() <= 3650);
        let (Some(days), true) = (days, ["today", "start", "due"].contains(&base)) else {
            return Ok(None);
        };
        let day = self.value(loaded, base)?.unwrap_or_default();
        let day = dates::parse_date(&day);
        Ok(Some(day.map_or_else(String::new, |day| {
            dates::date_text(day + days * dates::DAY)
        })))
    }

    pub fn computed(&self, loaded: &Loaded, word: &str) -> Result<Option<String>> {
        if word.matches('{').count() > MOST_WORDS {
            return Ok(None);
        }
        if let Some(query) = word.strip_prefix("issues:") {
            return listed(loaded, &self.filled(loaded, query, quoted)?).map(Some);
        }
        if let Some(query) = word.strip_prefix("count:") {
            let (_, total) = found(loaded, &self.filled(loaded, query, quoted)?, 1)?;
            return Ok(Some(total.to_string()));
        }
        if let Some(sum) = word.strip_prefix('=') {
            return sums::result(&self.filled(loaded, sum, counted)?).map(Some);
        }
        self.shifted(loaded, word)
    }
}
