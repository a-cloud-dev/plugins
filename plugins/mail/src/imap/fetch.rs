use super::command::{FetchItem, Section, SectionSpec, SeqSet};
use super::dates::format_internal;
use super::reply::Reply;
use super::section::{Range, fields, label, range};
use super::select::flags;
use super::session::{Handled, Session, Stop};
use super::shown::{envelope, structure};
use crate::gate::ports;
use crate::mime::Part;
use crate::store::programs::Line;
use crate::wire::raw_of;

const PLAIN_AT_ONCE: usize = 1000;
const WHOLE_AT_ONCE: usize = 50;
const AHEAD: u32 = 32 * 1024;
const PIECE: u64 = 384 * 1024;
const FULL: usize = 128 * 1024;

struct Mail {
    line: Line,
    shape: Part,
    start: Vec<u8>,
    is_newly_seen: bool,
}

fn needs(items: &[FetchItem]) -> Option<u32> {
    let mut found = None;
    for item in items {
        match item {
            FetchItem::Envelope | FetchItem::BodyStructure { .. } => found = found.or(Some(0)),
            FetchItem::Section { section, .. } => match section.spec {
                Some(SectionSpec::Header | SectionSpec::HeaderFields { .. })
                    if section.path.is_empty() =>
                {
                    found = found.or(Some(0));
                }
                _ => return Some(AHEAD),
            },
            _ => {}
        }
    }
    found
}

fn marks_seen(items: &[FetchItem]) -> bool {
    items
        .iter()
        .any(|item| matches!(item, FetchItem::Section { peek: false, .. }))
}

fn lost() -> Stop {
    Stop::Bye("a message could not be read to its end")
}

impl Session {
    pub(super) fn chosen(&self, is_uid: bool, set: &SeqSet) -> Handled<Vec<i64>> {
        let uids = &self.selected()?.uids;
        Ok(match is_uid {
            true => uids.within_uids(set),
            false => uids.within_seqs(set),
        })
    }

    pub(super) async fn fetch(
        &mut self,
        is_uid: bool,
        set: &SeqSet,
        items: &[FetchItem],
        since: Option<(u64, bool)>,
    ) -> Handled {
        self.enabled.condstore |= since.is_some() || items.contains(&FetchItem::ModSeq);
        let uids = self.chosen(is_uid, set)?;
        let folder = self.selected()?.folder.id;
        let after = since.map_or(0, |(seq, _)| i64::try_from(seq).unwrap_or(i64::MAX));
        if since.is_some_and(|(_, vanished)| vanished) && self.enabled.qresync {
            self.vanished(Some(set), after).await?;
        }
        let ahead = needs(items);
        let at_once = match ahead {
            Some(_) => WHOLE_AT_ONCE,
            None => PLAIN_AT_ONCE,
        };
        let is_marking = marks_seen(items) && !self.selected()?.read_only;
        let mut left = uids.as_slice();
        while !left.is_empty() {
            let batch = left[..left.len().min(at_once)].to_vec();
            let lines = self.ask(ports::lines(folder, batch.clone(), ahead)).await?;
            let Some(last) = lines.last().map(|line| line.uid) else {
                left = &left[batch.len()..];
                continue;
            };
            let is_cut = ahead.is_some() && batch.last() != Some(&last);
            let done = batch.iter().filter(|uid| !is_cut || **uid <= last).count();
            left = &left[done..];
            let lines = lines.into_iter().filter(|line| line.seq > after).collect();
            self.show(lines, items, is_marking).await?;
        }
        Ok(Reply::ok("FETCH completed"))
    }

    async fn show(&mut self, lines: Vec<Line>, items: &[FetchItem], marks: bool) -> Handled<()> {
        let unseen = lines.iter().filter(|line| marks && !line.seen);
        let unseen: Vec<i64> = unseen.map(|line| line.uid).collect();
        let mut marked = None;
        if !unseen.is_empty() {
            let folder = self.selected()?.folder.id;
            let seen = crate::store::Marks {
                seen: Some(true),
                ..Default::default()
            };
            let done = self.ask(ports::mark(folder, unseen, seen, None)).await?;
            marked = Some(done.seq);
            if let Some(selected) = &mut self.selected {
                selected.told.push(done.seq);
            }
        }
        for mut line in lines {
            let is_newly_seen = marks && !line.seen;
            if let Some(seq) = marked.filter(|_| is_newly_seen) {
                (line.seen, line.seq) = (true, seq);
            }
            let mail = Mail {
                shape: line.shape.take().unwrap_or_default(),
                start: raw_of(&line.start).unwrap_or_default(),
                is_newly_seen,
                line,
            };
            self.show_one(&mail, items).await?;
            if self.stream.waiting() > FULL {
                self.stream.flush().await?;
            }
        }
        Ok(())
    }

    async fn show_one(&mut self, mail: &Mail, items: &[FetchItem]) -> Handled<()> {
        let line = &mail.line;
        let Some(seq) = self.selected()?.uids.seq_of(line.uid) else {
            return Ok(());
        };
        self.stream.say(format!("* {seq} FETCH ("));
        let mut gap = "";
        if mail.is_newly_seen && !items.contains(&FetchItem::Flags) {
            self.stream.say(flags(line));
            gap = " ";
        }
        for item in items {
            self.stream.say(gap);
            gap = " ";
            match item {
                FetchItem::Flags => self.stream.say(flags(line)),
                FetchItem::Uid => self.stream.say(format!("UID {}", line.uid)),
                FetchItem::InternalDate => {
                    let date = format_internal(line.at);
                    self.stream.say(format!("INTERNALDATE \"{date}\""));
                }
                FetchItem::Size => self.stream.say(format!("RFC822.SIZE {}", line.size)),
                FetchItem::ModSeq => self.stream.say(format!("MODSEQ ({})", line.seq)),
                FetchItem::Envelope => {
                    let mut out = b"ENVELOPE ".to_vec();
                    envelope(
                        &mut out,
                        mail.shape
                            .envelope
                            .as_deref()
                            .unwrap_or(&Default::default()),
                    );
                    self.stream.say(out);
                }
                FetchItem::BodyStructure { extended } => {
                    let name = if *extended { "BODYSTRUCTURE " } else { "BODY " };
                    let mut out = name.as_bytes().to_vec();
                    structure(&mut out, &mail.shape, *extended);
                    self.stream.say(out);
                }
                FetchItem::Section {
                    section,
                    partial,
                    legacy,
                    ..
                } => {
                    let name = legacy.map(str::to_owned);
                    let name = name.unwrap_or_else(|| format!("BODY[{}]", label(section)));
                    self.show_section(mail, name, section, *partial).await?;
                }
            }
        }
        self.stream.say(")\r\n");
        Ok(())
    }

    async fn show_section(
        &mut self,
        mail: &Mail,
        name: String,
        section: &Section,
        partial: Option<(u64, u64)>,
    ) -> Handled<()> {
        let size = u64::try_from(mail.line.size).unwrap_or(0);
        let Some(found) = range(&mail.shape, size, section) else {
            self.stream.say(format!("{name} NIL"));
            return Ok(());
        };
        let origin = partial.map_or(String::new(), |(start, _)| format!("<{start}>"));
        if let Some(SectionSpec::HeaderFields { names, exclude }) = &section.spec {
            let most = Range {
                end: found.end.min(found.start + PIECE),
                ..found
            };
            let head = self.bytes(mail, most).await?;
            let whole = fields(&head, names, *exclude);
            let part = Range {
                start: 0,
                end: whole.len() as u64,
            };
            let part = part.part(partial);
            let at = |place: u64| usize::try_from(place).unwrap_or(usize::MAX);
            let some = &whole[at(part.start)..at(part.end)];
            self.stream
                .say(format!("{name}{origin} {{{}}}\r\n", some.len()));
            self.stream.say(some);
            return Ok(());
        }
        let mut left = found.part(partial);
        self.stream
            .say(format!("{name}{origin} {{{}}}\r\n", left.size()));
        while left.size() > 0 {
            let next = Range {
                start: left.start,
                end: left.end.min(left.start + PIECE),
            };
            let some = self.bytes(mail, next).await?;
            self.stream.say(some);
            if self.stream.waiting() > FULL {
                self.stream.flush().await?;
            }
            left.start = next.end;
        }
        Ok(())
    }

    async fn bytes(&self, mail: &Mail, wanted: Range) -> Handled<Vec<u8>> {
        let place = |place: u64| usize::try_from(place).unwrap_or(usize::MAX);
        if let Some(found) = mail.start.get(place(wanted.start)..place(wanted.end)) {
            return Ok(found.to_vec());
        }
        let size = u32::try_from(wanted.size()).unwrap_or(u32::MAX);
        let step = ports::part_of(mail.line.letter, wanted.start, size);
        let text = self.ask(step).await.map_err(|_| lost())?;
        let found = raw_of(&text).filter(|found| found.len() as u64 == wanted.size());
        found.ok_or_else(lost)
    }
}
