use super::command::{SeqSet, StoreMode};
use super::reply::Reply;
use super::session::{Handled, Session};
use super::uids::set_text;
use crate::gate::ports;
use crate::smtp::Pile;
use crate::store::{Marks, Words};
use crate::wire::packed::text_of;

const AT_ONCE: usize = 1000;

fn marks(mode: StoreMode, flags: &[String]) -> Marks {
    let is_named = |name: &str| flags.iter().any(|flag| flag == name);
    let system = |name: &str| match (mode, is_named(name)) {
        (StoreMode::Replace, is_named) => Some(is_named),
        (StoreMode::Add, true) => Some(true),
        (StoreMode::Remove, true) => Some(false),
        _ => None,
    };
    let words = flags.iter().filter(|flag| !flag.starts_with('\\'));
    let words: Vec<String> = words.cloned().collect();
    Marks {
        seen: system("\\Seen"),
        answered: system("\\Answered"),
        flagged: system("\\Flagged"),
        deleted: system("\\Deleted"),
        draft: system("\\Draft"),
        words: match mode {
            StoreMode::Replace => Words {
                only: Some(words),
                ..Words::default()
            },
            StoreMode::Add => Words {
                add: words,
                ..Words::default()
            },
            StoreMode::Remove => Words {
                remove: words,
                ..Words::default()
            },
        },
    }
}

impl Session {
    pub(super) async fn store(
        &mut self,
        (is_uid, set): (bool, &SeqSet),
        (mode, flags): (StoreMode, &[String]),
        silent: bool,
        unchanged_since: Option<u64>,
    ) -> Handled {
        let folder = self.writable()?.folder.id;
        let uids = self.chosen(is_uid, set)?;
        self.enabled.condstore |= unchanged_since.is_some();
        let since = unchanged_since.map(|seq| i64::try_from(seq).unwrap_or(i64::MAX));
        let marks = marks(mode, flags);
        let mut refused = Vec::new();
        for some in uids.chunks(AT_ONCE) {
            let step = ports::mark(folder, some.to_vec(), marks.clone(), since);
            let done = self.ask(step).await?;
            if !silent {
                let lines = self.ask(ports::lines(folder, some.to_vec(), None)).await?;
                for line in lines
                    .iter()
                    .filter(|line| !done.refused.contains(&line.uid))
                {
                    self.tell(line)?;
                }
            }
            if let Some(selected) = self.selected.as_mut() {
                let is_known = !silent || !self.enabled.condstore;
                selected.told.extend(is_known.then_some(done.seq));
            }
            refused.extend(done.refused);
        }
        if refused.is_empty() {
            return Ok(Reply::ok("STORE completed"));
        }
        let uids = &self.selected()?.uids;
        let numbers: Vec<i64> = match is_uid {
            true => refused,
            false => refused
                .iter()
                .filter_map(|uid| uids.seq_of(*uid).map(i64::from))
                .collect(),
        };
        let code = format!("MODIFIED {}", set_text(&numbers));
        Ok(Reply::ok_code(code, "some were changed meanwhile"))
    }

    pub(super) async fn transfer(
        &mut self,
        (is_uid, set): (bool, &SeqSet),
        name: &str,
        keep: bool,
    ) -> Handled {
        let from = match keep {
            true => self.selected()?.folder.id,
            false => self.writable()?.folder.id,
        };
        let uids = self.chosen(is_uid, set)?;
        let to = self.target(name).await?;
        let mut pairs: Vec<(i64, i64)> = Vec::new();
        for some in uids.chunks(AT_ONCE) {
            let step = ports::transfer(from, some.to_vec(), to.id, keep);
            pairs.extend(self.ask(step).await?);
        }
        if pairs.is_empty() {
            return Ok(Reply::ok("nothing to do"));
        }
        let (old, new): (Vec<i64>, Vec<i64>) = pairs.into_iter().unzip();
        let code = format!(
            "COPYUID {} {} {}",
            to.validity,
            set_text(&old),
            set_text(&new)
        );
        if keep {
            return Ok(Reply::ok_code(code, "COPY completed"));
        }
        self.stream.say(format!("* OK [{code}] moved\r\n"));
        Ok(Reply::ok("MOVE completed"))
    }

    pub(super) async fn append(
        &mut self,
        name: &str,
        flags: Vec<String>,
        date: Option<i64>,
        pile: &Pile,
    ) -> Handled {
        let folder = self.target(name).await?;
        let marks = marks(StoreMode::Replace, &flags);
        let pieces = pile.pieces.clone();
        let last = text_of(&pile.open);
        let step = ports::append(folder.id, marks, date, pieces, last);
        let uid = self.ask(step).await?;
        let code = format!("APPENDUID {} {uid}", folder.validity);
        Ok(Reply::ok_code(code, "APPEND completed"))
    }
}
