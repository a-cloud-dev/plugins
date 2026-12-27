use std::time::Duration;

use super::command::{QResync, SelectParams, SeqSet};
use super::reply::{Reply, untagged_ok_code};
use super::session::{Handled, Selected, Session, Stop};
use super::uids::{Uids, set_text};
use crate::gate::ports;
use crate::store::programs::Line;
use crate::wire::{Next, Wire};

const FLAGS: &str = "* FLAGS (\\Answered \\Flagged \\Deleted \\Seen \\Draft)\r\n";
const PERMANENT: &str = "PERMANENTFLAGS (\\Answered \\Flagged \\Deleted \\Seen \\Draft \\*)";
const STILL_HERE: Duration = Duration::from_secs(120);
const MOST_WAITS: u32 = 15;

pub fn flags(line: &Line) -> String {
    let own = [
        (line.seen, "\\Seen"),
        (line.answered, "\\Answered"),
        (line.flagged, "\\Flagged"),
        (line.deleted, "\\Deleted"),
        (line.draft, "\\Draft"),
    ];
    let own = own.iter().filter(|(is_set, _)| *is_set);
    let names = own.map(|(_, name)| *name);
    let all: Vec<&str> = names
        .chain(line.keywords.iter().map(String::as_str))
        .collect();
    format!("FLAGS ({})", all.join(" "))
}

fn among(set: &SeqSet, highest: i64) -> impl Fn(&i64) -> bool {
    let ranges = set.resolve(u64::try_from(highest).unwrap_or(0));
    move |uid| {
        let uid = u64::try_from(*uid).unwrap_or(0);
        ranges
            .iter()
            .any(|(low, high)| (*low..=*high).contains(&uid))
    }
}

impl Session {
    pub(super) async fn select(
        &mut self,
        name: &str,
        params: SelectParams,
        read_only: bool,
    ) -> Handled {
        self.selected = None;
        if params.qresync.is_some() && !self.enabled.qresync {
            return Ok(Reply::bad("ENABLE QRESYNC first"));
        }
        self.enabled.condstore |= params.condstore;
        let id = self.folder(name).await?.id;
        let opened = self.ask(ports::open(id)).await?;
        let uids = Uids::read(&opened.uids);
        let folder = opened.folder;
        let mut out = format!("{FLAGS}* {} EXISTS\r\n* 0 RECENT\r\n", uids.count()).into_bytes();
        let mut say = |code: &str, text: &str| untagged_ok_code(&mut out, code, text);
        if let Some(seq) = opened.unseen.and_then(|uid| uids.seq_of(uid)) {
            say(&format!("UNSEEN {seq}"), "first unseen message");
        }
        say(&format!("UIDVALIDITY {}", folder.validity), "UIDs valid");
        say(&format!("UIDNEXT {}", folder.next_uid), "next UID");
        say(&format!("HIGHESTMODSEQ {}", folder.seq), "highest");
        say(PERMANENT, "flags permitted");
        self.stream.say(out);
        self.selected = Some(Selected {
            uids,
            read_only,
            seq: folder.seq,
            folder,
            told: Vec::new(),
        });
        if let Some(resync) = &params.qresync {
            self.resync(resync).await?;
        }
        Ok(match read_only {
            true => Reply::ok_code("READ-ONLY", "mailbox examined"),
            false => Reply::ok_code("READ-WRITE", "mailbox opened"),
        })
    }

    async fn resync(&mut self, resync: &QResync) -> Handled<()> {
        let folder = &self.selected()?.folder;
        if i64::from(resync.uidvalidity) != folder.validity {
            return Ok(());
        }
        let since = i64::try_from(resync.modseq).unwrap_or(i64::MAX);
        self.vanished(resync.known_uids.as_ref(), since).await?;
        self.tell_changed(since).await
    }

    pub(super) async fn vanished(&mut self, set: Option<&SeqSet>, since: i64) -> Handled<()> {
        let folder = &self.selected()?.folder;
        let (id, highest) = (folder.id, folder.next_uid - 1);
        let found = self
            .ask(ports::since(id, since, i64::from(u32::MAX)))
            .await?;
        let gone = Uids::read(&found.gone).all().into_iter();
        let gone: Vec<i64> = match set {
            Some(set) => gone.filter(among(set, highest)).collect(),
            None => gone.collect(),
        };
        if !gone.is_empty() {
            let line = format!("* VANISHED (EARLIER) {}\r\n", set_text(&gone));
            self.stream.say(line);
        }
        Ok(())
    }

    async fn tell_changed(&mut self, since: i64) -> Handled<()> {
        let mut after = 0;
        loop {
            let id = self.selected()?.folder.id;
            let lines = self.ask(ports::changed(id, since, after)).await?;
            let Some(last) = lines.last() else {
                return Ok(());
            };
            after = last.uid;
            for line in &lines {
                self.tell(line)?;
            }
            self.stream.flush().await?;
        }
    }

    pub(super) fn tell(&mut self, line: &Line) -> Handled<()> {
        let selected = self.selected()?;
        let Some(seq) = selected.uids.seq_of(line.uid) else {
            return Ok(());
        };
        if selected.told.contains(&line.seq) {
            return Ok(());
        }
        let modseq = match self.enabled.condstore {
            true => format!(" MODSEQ ({})", line.seq),
            false => String::new(),
        };
        let uid = line.uid;
        let text = format!("* {seq} FETCH (UID {uid} {}{modseq})\r\n", flags(line));
        self.stream.say(text);
        Ok(())
    }

    pub(super) async fn sync(&mut self, may_shrink: bool) -> Handled<()> {
        let Some(selected) = &self.selected else {
            return Ok(());
        };
        let (id, since) = (selected.folder.id, selected.seq);
        let last = i64::from(selected.uids.last().unwrap_or(0));
        let found = match self.ask(ports::since(id, since, last)).await {
            Ok(found) => found,
            Err(Stop::Refused(reply)) if reply.code.as_deref() == Some("NONEXISTENT") => {
                return Err(Stop::Bye("the selected mailbox was deleted"));
            }
            Err(Stop::Refused(_)) => return Ok(()),
            Err(stop) => return Err(stop),
        };
        let Some(selected) = self.selected.as_mut().filter(|_| found.seq > since) else {
            return Ok(());
        };
        let gone: Vec<i64> = Uids::read(&found.gone)
            .all()
            .into_iter()
            .filter(|uid| selected.uids.seq_of(*uid).is_some())
            .collect();
        if !gone.is_empty() && !may_shrink {
            return Ok(());
        }
        let reports = selected.uids.remove(&gone);
        let mut out = String::new();
        if self.enabled.qresync && !gone.is_empty() {
            out.push_str(&format!("* VANISHED {}\r\n", set_text(&gone)));
        } else {
            out.extend(reports.iter().map(|seq| format!("* {seq} EXPUNGE\r\n")));
        }
        self.stream.say(out);
        self.tell_changed(since).await?;
        let Some(selected) = self.selected.as_mut() else {
            return Ok(());
        };
        let before = selected.uids.count();
        selected.uids.extend(&found.new);
        selected.seq = found.seq;
        selected.told.clear();
        let total = selected.uids.count();
        if total > before {
            self.stream.say(format!("* {total} EXISTS\r\n"));
        }
        Ok(())
    }

    pub(super) async fn close(&mut self) -> Handled {
        let selected = self.selected()?;
        if !selected.read_only {
            self.ask(ports::expunge(selected.folder.id, None)).await?;
        }
        self.selected = None;
        Ok(Reply::ok("CLOSE completed"))
    }

    pub(super) async fn expunge(&mut self, set: Option<&SeqSet>) -> Handled {
        let selected = self.writable()?;
        let uids = set.map(|set| selected.uids.within_uids(set));
        self.ask(ports::expunge(selected.folder.id, uids)).await?;
        self.sync(true).await?;
        let seq = self.selected()?.seq;
        Ok(match self.enabled.condstore {
            true => Reply::ok_code(format!("HIGHESTMODSEQ {seq}"), "EXPUNGE completed"),
            false => Reply::ok("EXPUNGE completed"),
        })
    }

    pub(super) async fn idle(&mut self) -> Handled {
        if let Some(person) = &self.person {
            self.stream.wire.listen(person)?;
        }
        self.stream.say("+ idling\r\n");
        let mut waits = 0;
        while waits < MOST_WAITS {
            self.sync(true).await?;
            self.stream.calm();
            match self.stream.line_or_news(1024, STILL_HERE).await? {
                Next::Found(Some(line)) if line.trim_ascii().eq_ignore_ascii_case(b"DONE") => {
                    return Ok(Reply::ok("IDLE completed"));
                }
                Next::Found(None) => {}
                Next::Late => {
                    self.stream.say("* OK still here\r\n");
                    waits += 1;
                }
                Next::Gone => return Err(Stop::Gone),
                _ => return Ok(Reply::bad("DONE is expected")),
            }
        }
        Err(Stop::Bye("nothing was said for too long"))
    }
}
