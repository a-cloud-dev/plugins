use std::collections::{BTreeMap, BTreeSet};

use acloud::prelude::*;
use acloud::serde_json::Value;

use super::hosts::{Host, Kind};
use super::repository::{Change, Sent};
use crate::language::refuse;
use crate::paths;

const MOST_PAGES: usize = 20;
const PER_PAGE: usize = 100;
const LINK: &str = "120000";
const PART: &str = "160000";
const PLAIN: &str = "100644";

pub struct Far {
    pub mark: String,
    pub mode: String,
}

#[derive(Default)]
pub struct Tree {
    pub root: String,
    pub asked: usize,
    files: BTreeMap<String, Far>,
    folders: BTreeSet<String>,
}

pub enum Fit {
    Send,
    Same,
    Kept,
}

fn words<'a>(value: &'a Value, name: &str) -> &'a str {
    value[name].as_str().unwrap_or_default()
}

fn unreadable() -> Error {
    refuse(
        "The state of the repository could not be read. Try again later",
        "Der Stand des Repositorys war nicht lesbar. Versuch es später noch einmal",
    )
}

fn too_many() -> Error {
    refuse(
        "This repository has too many files to compare them: at most 2,000",
        "Dieses Repository hat zu viele Dateien, um sie zu vergleichen: höchstens 2.000",
    )
}

impl Tree {
    fn add(&mut self, entries: &[Value]) {
        for one in entries {
            let path = words(one, "path").to_owned();
            self.folders.extend(paths::folders(&path));
            if words(one, "type") == "tree" {
                self.folders.insert(path);
                continue;
            }
            let mark = one["sha"].as_str().unwrap_or_else(|| words(one, "id"));
            let far = Far {
                mark: mark.to_owned(),
                mode: words(one, "mode").to_owned(),
            };
            self.files.insert(path, far);
        }
    }

    pub fn has(&self, path: &str) -> bool {
        self.files.contains_key(path)
    }

    pub fn mark(&self, path: &str) -> Option<&str> {
        self.files.get(path).map(|far| far.mark.as_str())
    }

    pub fn plain(&self) -> (Vec<String>, usize) {
        let all = self.files.iter();
        let all = all.filter(|(path, _)| !paths::is_leaving(path));
        let (good, odd): (Vec<_>, Vec<_>) = all.partition(|(path, far)| {
            ![LINK, PART].contains(&far.mode.as_str()) && paths::clean(path).is_ok()
        });
        let good = good.into_iter().map(|(path, _)| path.clone());
        (good.collect(), odd.len())
    }

    pub fn mode(&self, path: &str) -> &str {
        self.files.get(path).map_or(PLAIN, |far| &far.mode)
    }

    pub fn known(&self, change: Change) -> Change {
        let before = self.files.get(&change.path).map(|far| far.mark.clone());
        Change { before, ..change }
    }

    pub fn fit(&self, change: &Change) -> Result<Fit> {
        let there = self.files.get(&change.path);
        if matches!(change.sent, Sent::Gone) {
            return Ok(match there {
                None => Fit::Same,
                Some(far) if change.before.as_ref() == Some(&far.mark) => Fit::Send,
                Some(_) => Fit::Kept,
            });
        }
        Ok(match (there, &change.before) {
            (Some(far), _) if far.mode == LINK => Fit::Kept,
            (Some(far), Some(before)) if far.mark == *before => Fit::Send,
            (Some(far), _) if change.is(&far.mark)? => Fit::Same,
            (Some(_), _) | (None, Some(_)) => Fit::Kept,
            (None, None) => {
                let is_blocked = self.folders.contains(&change.path)
                    || paths::folders(&change.path).iter().any(|one| self.has(one));
                if is_blocked { Fit::Kept } else { Fit::Send }
            }
        })
    }
}

impl Host {
    pub fn tree(&self, head: &str) -> Result<Tree> {
        match self.kind {
            Kind::Github => self.whole_tree(head),
            Kind::Gitlab => self.paged_tree(|page| {
                format!(
                    "/repository/tree?ref={head}&recursive=true&per_page={PER_PAGE}&page={page}"
                )
            }),
            Kind::Gitea => {
                self.paged_tree(|page| format!("/git/trees/{head}?recursive=true&page={page}"))
            }
        }
    }

    fn whole_tree(&self, head: &str) -> Result<Tree> {
        let commit = self.found(&format!("/git/commits/{head}"))?;
        let mark = commit
            .as_ref()
            .and_then(|commit| commit.pointer("/tree/sha"))
            .and_then(Value::as_str)
            .filter(|mark| !mark.is_empty())
            .ok_or_else(unreadable)?;
        let found = self.found(&format!("/git/trees/{mark}?recursive=1"))?;
        let found = found.ok_or_else(unreadable)?;
        if found["truncated"] == true {
            return Err(too_many());
        }
        let mut tree = Tree {
            root: mark.to_owned(),
            asked: 2,
            ..Tree::default()
        };
        tree.add(found["tree"].as_array().ok_or_else(unreadable)?);
        Ok(tree)
    }

    fn paged_tree(&self, path: impl Fn(usize) -> String) -> Result<Tree> {
        let mut tree = Tree::default();
        for page in 1..=MOST_PAGES {
            let found = self.found(&path(page))?.ok_or_else(unreadable)?;
            let entries = found.as_array().or_else(|| found["tree"].as_array());
            let entries = entries.ok_or_else(unreadable)?;
            tree.add(entries);
            tree.asked = page;
            let has_more = match self.kind {
                Kind::Gitea => found["truncated"] == true,
                _ => entries.len() == PER_PAGE,
            };
            if !has_more || entries.is_empty() {
                return Ok(tree);
            }
        }
        Err(too_many())
    }
}
