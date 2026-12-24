use super::command::{Command, ListArgs, StatusItem};
use super::reply::{Reply, string};
use super::session::{Handled, Session};
use super::utf7;
use crate::gate::ports;
use crate::smtp::LARGEST;
use crate::store::programs::Shown;
use crate::store::{ARCHIVE, DRAFTS, JUNK, SENT, TRASH};

fn special(kind: &str) -> Option<&'static str> {
    Some(match kind {
        ARCHIVE => "\\Archive",
        DRAFTS => "\\Drafts",
        JUNK => "\\Junk",
        SENT => "\\Sent",
        TRASH => "\\Trash",
        _ => return None,
    })
}

pub fn matches(pattern: &str, name: &str) -> bool {
    let (pattern, name): (Vec<char>, Vec<char>) =
        (pattern.chars().collect(), name.chars().collect());
    let mut open = vec![false; name.len() + 1];
    open[0] = true;
    for letter in pattern {
        let mut next = vec![false; name.len() + 1];
        for at in 0..=name.len() {
            next[at] = match letter {
                '*' => open[at] || (at > 0 && next[at - 1]),
                '%' => open[at] || (at > 0 && next[at - 1] && name[at - 1] != '/'),
                letter => at > 0 && open[at - 1] && name[at - 1] == letter,
            };
        }
        open = next;
    }
    open[name.len()]
}

fn with_inbox(pattern: String) -> String {
    match pattern.split_at_checked(5) {
        Some((start, rest)) if start.eq_ignore_ascii_case("INBOX") => format!("INBOX{rest}"),
        _ => pattern,
    }
}

fn line(keyword: &str, attributes: &[&str], folder: &Shown) -> Vec<u8> {
    let mut line = format!("* {keyword} ({}) \"/\" ", attributes.join(" ")).into_bytes();
    string(&mut line, utf7::encode(&folder.name).as_bytes());
    line.extend_from_slice(b"\r\n");
    line
}

impl Session {
    pub(super) async fn folder(&self, name: &str) -> Handled<Shown> {
        let all = self.ask(ports::folders()).await?;
        let found = all.into_iter().find(|one| one.name == name);
        found.ok_or_else(|| Reply::no_code("NONEXISTENT", "no such mailbox").into())
    }

    pub(super) async fn target(&self, name: &str) -> Handled<Shown> {
        self.folder(name).await.map_err(|stop| match stop {
            super::session::Stop::Refused(reply)
                if reply.code.as_deref() == Some("NONEXISTENT") =>
            {
                Reply::no_code("TRYCREATE", "no such mailbox").into()
            }
            stop => stop,
        })
    }

    pub(super) async fn perform_on_boxes(&mut self, command: Command) -> Handled {
        match command {
            Command::Select {
                mailbox,
                params,
                read_only,
            } => self.select(&mailbox, params, read_only).await,
            Command::Create(name) => {
                let name = name.trim_end_matches('/').to_owned();
                self.ask(ports::create(name)).await?;
                Ok(Reply::ok("CREATE completed"))
            }
            Command::Delete(name) => {
                let id = self.folder(&name).await?.id;
                self.ask(ports::delete(id)).await?;
                self.selected.take_if(|selected| selected.folder.id == id);
                Ok(Reply::ok("DELETE completed"))
            }
            Command::Rename(from, to) => {
                let id = self.folder(&from).await?.id;
                self.ask(ports::rename(id, to)).await?;
                Ok(Reply::ok("RENAME completed"))
            }
            Command::Subscribe(name) => {
                self.folder(&name).await?;
                Ok(Reply::ok("SUBSCRIBE completed"))
            }
            Command::Unsubscribe(_) => Ok(Reply::no_code("CANNOT", "every mailbox is subscribed")),
            Command::List(args) => self.list(&args).await,
            Command::Lsub { reference, pattern } => {
                let pattern = with_inbox(format!("{reference}{pattern}"));
                for folder in self.ask(ports::folders()).await? {
                    if matches(&pattern, &folder.name) {
                        self.stream.say(line("LSUB", &[], &folder));
                    }
                }
                Ok(Reply::ok("LSUB completed"))
            }
            Command::Status { mailbox, items } => {
                let folder = self.folder(&mailbox).await?;
                self.status(&folder, &items).await?;
                Ok(Reply::ok("STATUS completed"))
            }
            _ => Ok(Reply::bad("unknown command")),
        }
    }

    async fn list(&mut self, args: &ListArgs) -> Handled {
        if args.reference.is_empty() && args.patterns.iter().all(String::is_empty) {
            self.stream.say("* LIST (\\Noselect) \"/\" \"\"\r\n");
            return Ok(Reply::ok("LIST completed"));
        }
        let patterns = args.patterns.iter();
        let patterns: Vec<String> = patterns
            .map(|pattern| with_inbox(format!("{}{pattern}", args.reference)))
            .collect();
        let mut all = self.ask(ports::folders()).await?;
        all.sort_by(|one, other| one.name.cmp(&other.name));
        for folder in &all {
            let special = special(&folder.kind);
            let is_wanted = patterns.iter().any(|one| matches(one, &folder.name))
                && (special.is_some() || !args.special_use_only);
            if !is_wanted {
                continue;
            }
            let inside = format!("{}/", folder.name);
            let mut attributes = match all.iter().any(|one| one.name.starts_with(&inside)) {
                true => vec!["\\HasChildren"],
                false => vec!["\\HasNoChildren"],
            };
            attributes.extend(special);
            if args.return_subscribed || args.subscribed_only {
                attributes.push("\\Subscribed");
            }
            self.stream.say(line("LIST", &attributes, folder));
            if let Some(items) = &args.return_status {
                self.status(folder, items).await?;
            }
        }
        Ok(Reply::ok("LIST completed"))
    }

    async fn status(&mut self, folder: &Shown, items: &[StatusItem]) -> Handled<()> {
        self.enabled.condstore |= items.contains(&StatusItem::HighestModSeq);
        let totals = self.ask(ports::totals(folder.id)).await?;
        let largest = i64::try_from(LARGEST).unwrap_or(i64::MAX);
        let parts = items.iter().map(|item| {
            let (name, value) = match item {
                StatusItem::Messages => ("MESSAGES", totals.letters),
                StatusItem::Recent => ("RECENT", 0),
                StatusItem::UidNext => ("UIDNEXT", folder.next_uid),
                StatusItem::UidValidity => ("UIDVALIDITY", folder.validity),
                StatusItem::Unseen => ("UNSEEN", totals.unseen),
                StatusItem::Deleted => ("DELETED", totals.deleted),
                StatusItem::Size => ("SIZE", totals.size),
                StatusItem::HighestModSeq => ("HIGHESTMODSEQ", folder.seq),
                StatusItem::AppendLimit => ("APPENDLIMIT", largest),
            };
            format!("{name} {value}")
        });
        let parts: Vec<String> = parts.collect();
        let mut line = b"* STATUS ".to_vec();
        string(&mut line, utf7::encode(&folder.name).as_bytes());
        line.extend_from_slice(format!(" ({})\r\n", parts.join(" ")).as_bytes());
        self.stream.say(line);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn patterns_stop_at_a_folder_or_go_through_all() {
        assert!(matches("*", "Work/2026"));
        assert!(!matches("%", "Work/2026"));
        assert!(matches("Work/%", "Work/2026"));
        assert!(matches("W*6", "Work/2026"));
        assert!(!matches("Work", "Work/2026"));
        assert!(matches(&"*a".repeat(500), &"a".repeat(1000)));
    }
}
