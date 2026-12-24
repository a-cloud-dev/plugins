use std::future::Future;
use std::pin::Pin;

use super::command::{SearchKey, SearchReturn};
use super::reply::Reply;
use super::session::{Handled, Session};
use super::uids::set_text;
use crate::gate::ports;
use crate::store::{Hunt, Inside};

const DAY: i64 = 86_400;
const MOST_READ: usize = 5000;
const READ_AT_ONCE: usize = 50;

type Eval<'a> = Pin<Box<dyn Future<Output = Handled<Vec<i64>>> + 'a>>;

fn both(one: &[i64], other: &[i64]) -> Vec<i64> {
    let kept = one.iter().filter(|uid| other.binary_search(uid).is_ok());
    kept.copied().collect()
}

fn number(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn hunt(key: &SearchKey) -> Option<Hunt> {
    let mut hunt = Hunt::default();
    match key {
        SearchKey::Flag(name, is_set) => {
            let place = match *name {
                "answered" => &mut hunt.answered,
                "deleted" => &mut hunt.deleted,
                "draft" => &mut hunt.draft,
                "flagged" => &mut hunt.flagged,
                _ => &mut hunt.seen,
            };
            *place = Some(*is_set);
        }
        SearchKey::Keyword(word, is_set) => {
            hunt.word = Some(word.to_ascii_lowercase());
            hunt.has_word = *is_set;
        }
        SearchKey::Since(day) => hunt.from = Some(*day),
        SearchKey::Before(day) => hunt.before = Some(*day),
        SearchKey::On(day) => (hunt.from, hunt.before) = (Some(*day), Some(day + DAY)),
        SearchKey::SentSince(day) => hunt.sent_from = Some(*day),
        SearchKey::SentBefore(day) => hunt.sent_before = Some(*day),
        SearchKey::SentOn(day) => {
            (hunt.sent_from, hunt.sent_before) = (Some(*day), Some(day + DAY));
        }
        SearchKey::Larger(size) => hunt.larger = Some(number(*size)),
        SearchKey::Smaller(size) => hunt.smaller = Some(number(*size)),
        SearchKey::ModSeq(seq) => hunt.seq = Some(number(*seq)),
        SearchKey::Header(name, text) => {
            let is_id = name == "message-id";
            if !is_id && !["subject", "from", "to", "cc"].contains(&name.as_str()) {
                return None;
            }
            name.clone_into(&mut hunt.place);
            hunt.text = match is_id {
                true => text.trim().trim_matches(['<', '>']).to_owned(),
                false => text.clone(),
            };
        }
        _ => return None,
    }
    Some(hunt)
}

fn cost(key: &SearchKey) -> u8 {
    match key {
        SearchKey::Body(_) | SearchKey::Text(_) => 2,
        SearchKey::Header(..) if hunt(key).is_none() => 2,
        SearchKey::Not(inner) => cost(inner),
        SearchKey::Or(one, other) => cost(one).max(cost(other)),
        SearchKey::And(keys) => keys.iter().map(cost).max().unwrap_or(0),
        SearchKey::All | SearchKey::Uid(_) | SearchKey::Seq(_) => 0,
        _ => 1,
    }
}

fn answer(tag: &str, is_uid: bool, returns: &[SearchReturn], found: &[i64]) -> String {
    let mut line = format!("* ESEARCH (TAG \"{tag}\")");
    if is_uid {
        line.push_str(" UID");
    }
    for option in returns {
        let part = match option {
            SearchReturn::Min => found.first().map(|first| format!(" MIN {first}")),
            SearchReturn::Max => found.last().map(|last| format!(" MAX {last}")),
            SearchReturn::Count => Some(format!(" COUNT {}", found.len())),
            SearchReturn::All if found.is_empty() => None,
            SearchReturn::All => Some(format!(" ALL {}", set_text(found))),
        };
        line.push_str(&part.unwrap_or_default());
    }
    line
}

impl Session {
    pub(super) async fn search(
        &mut self,
        tag: &str,
        is_uid: bool,
        returns: Option<Vec<SearchReturn>>,
        key: &SearchKey,
    ) -> Handled {
        let found = self.among(key, self.selected()?.uids.all()).await?;
        let uids = &self.selected()?.uids;
        let found: Vec<i64> = match is_uid {
            true => found,
            false => found
                .iter()
                .filter_map(|uid| uids.seq_of(*uid).map(i64::from))
                .collect(),
        };
        let line = match returns {
            Some(returns) => answer(tag, is_uid, &returns, &found),
            None => {
                let numbers = found.iter().map(|one| format!(" {one}"));
                format!("* SEARCH{}", numbers.collect::<String>())
            }
        };
        self.stream.say(format!("{line}\r\n"));
        Ok(Reply::ok("SEARCH completed"))
    }

    fn among<'a>(&'a self, key: &'a SearchKey, within: Vec<i64>) -> Eval<'a> {
        Box::pin(async move {
            let selected = self.selected()?;
            Ok(match key {
                SearchKey::All | SearchKey::Old => within,
                SearchKey::New | SearchKey::Recent => Vec::new(),
                SearchKey::Uid(set) => both(&within, &selected.uids.within_uids(set)),
                SearchKey::Seq(set) => both(&within, &selected.uids.within_seqs(set)),
                SearchKey::Not(inner) => {
                    let inside = self.among(inner, within.clone()).await?;
                    let left = within
                        .iter()
                        .filter(|uid| inside.binary_search(uid).is_err());
                    left.copied().collect()
                }
                SearchKey::Or(one, other) => {
                    let mut found = self.among(one, within.clone()).await?;
                    found.extend(self.among(other, within).await?);
                    found.sort_unstable();
                    found.dedup();
                    found
                }
                SearchKey::And(keys) => {
                    let mut ordered: Vec<&SearchKey> = keys.iter().collect();
                    ordered.sort_by_key(|key| cost(key));
                    let mut found = within;
                    for key in ordered {
                        found = self.among(key, found).await?;
                    }
                    found
                }
                key => match hunt(key) {
                    Some(hunt) => {
                        let hits = self.ask(ports::hunt(selected.folder.id, hunt)).await?;
                        both(&within, &hits)
                    }
                    None => self.look(key, &within).await?,
                },
            })
        })
    }

    async fn look(&self, key: &SearchKey, within: &[i64]) -> Handled<Vec<i64>> {
        let inside = match key {
            SearchKey::Header(name, text) => Inside::Head(name.clone(), text.clone()),
            SearchKey::Body(text) => Inside::Body(text.clone()),
            SearchKey::Text(text) => Inside::Everywhere(text.clone()),
            _ => return Ok(Vec::new()),
        };
        if within.len() > MOST_READ {
            let text = "too many messages to read, add a date or a sender";
            return Err(Reply::no_code("LIMIT", text).into());
        }
        let folder = self.selected()?.folder.id;
        let mut found = Vec::new();
        for some in within.chunks(READ_AT_ONCE) {
            let step = ports::look(folder, some.to_vec(), inside.clone());
            found.extend(self.ask(step).await?);
        }
        Ok(found)
    }
}
