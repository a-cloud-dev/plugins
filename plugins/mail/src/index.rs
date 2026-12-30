use acloud::ErrorKind;
use acloud::prelude::*;
use acloud::search::{self, Entry};

use crate::acquaintance::{self, Fresh};
use crate::category::Sorter;
use crate::connected;
use crate::invitation;
use crate::jobs::{Delving, work};
use crate::mailbox::{self, Folders, Letter, Narrow, Part};
use crate::peek;
use crate::people::Me;
use crate::prefs;
use crate::spam;
use crate::subscriptions;

const SIFTED_AT_ONCE: usize = 100;
const LONGEST_PEOPLE: usize = 1000;
const TALKS_A_STEP: u32 = 10;
const NEWS_A_STEP: u32 = 40;
pub const LONGEST: usize = 16 * 1024;
pub const GOES_ON: &str = "mailtextgoeson";
pub const FILE_WAITS: &str = "mailfilewaits";
const LONGEST_READ: usize = LONGEST - 64;
const LONGEST_TITLE: usize = 280;
const FILES_READ: usize = 3;
const LARGEST_FILE: u64 = 1024 * 1024;

pub struct Hit {
    pub message: String,
    pub talk: String,
    pub piece: String,
    pub at: i64,
}

#[data]
pub struct Progress {
    pub complete: bool,
}

pub fn subject(id: Id) -> Subject {
    Subject::new("preference", id)
}

pub fn newest(
    about: &Subject,
    query: &str,
    after: Option<&str>,
    limit: u32,
) -> Result<(Vec<Hit>, Option<String>)> {
    let found = search::newest(query)
        .about(about)
        .after(after)
        .page(limit)?;
    let hits = found.hits.into_iter().filter_map(|hit| {
        let (_, talk) = hit.path.split_once("open=")?;
        Some(Hit {
            message: hit.id,
            talk: talk.to_owned(),
            piece: hit.snippet.replace(GOES_ON, "").replace(FILE_WAITS, ""),
            at: hit.changed_at.unix_micros(),
        })
    });
    Ok((hits.collect(), found.next))
}

pub fn sift(query: &str, ids: &[String]) -> Result<Vec<(String, bool)>> {
    let mut known = Vec::new();
    for some in ids.chunks(SIFTED_AT_ONCE) {
        let found = match search::sift(query, some) {
            Err(error) if error.kind() == ErrorKind::Invalid => return Ok(Vec::new()),
            found => found?,
        };
        known.extend(found.matching.into_iter().map(|id| (id, true)));
        known.extend(found.not_matching.into_iter().map(|id| (id, false)));
    }
    Ok(known)
}

pub fn forget(messages: &[String]) -> Result<()> {
    if messages.is_empty() {
        return Ok(());
    }
    search::remove(messages)
}

fn cut(text: &str, most: usize) -> &str {
    let mut end = text.len().min(most);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn apart(text: &str) -> String {
    let is_sign = |letter: char| !letter.is_alphanumeric();
    let glued = text.split_whitespace().filter(|word| {
        let word = word.trim_end_matches(is_sign);
        word.contains(is_sign)
    });
    let words = glued.flat_map(|word| word.split(is_sign));
    let words = words.filter(|word| !word.is_empty());
    words.collect::<Vec<&str>>().join(" ")
}

fn is_text(part: &Part) -> bool {
    part.size <= LARGEST_FILE && peek::is_text(&part.name, &part.media_type)
}

fn is_document(part: &Part) -> bool {
    peek::is_document(&part.name, &part.media_type, part.size)
}

fn inside(letter: &Letter, is_deep: bool) -> String {
    let mut room = peek::LARGEST_PACKED;
    let texts = letter
        .parts
        .iter()
        .filter(|part| is_text(part) || is_deep && is_document(part))
        .take(FILES_READ)
        .filter(|part| {
            let fits = part.size <= room;
            room -= if fits { part.size } else { 0 };
            fits
        })
        .filter_map(|part| mailbox::part(&letter.head.id, part.index).ok())
        .filter_map(|blob| peek::read(&blob).ok());
    texts
        .map(|peek| peek.text)
        .collect::<Vec<String>>()
        .join("\n")
}

pub fn delve(delving: &Delving) -> Result<()> {
    mailbox::on_behalf_of(&delving.person, || {
        let about = subject(prefs::load(&delving.person)?.id);
        let letters = mailbox::letters(std::slice::from_ref(&delving.letter))?;
        let page = connected::page(&delving.person, "all")?;
        let entries: Vec<Entry> = letters
            .iter()
            .map(|one| entry(&page, &about, one, true))
            .collect();
        search::put(&entries)
    })
}

fn entry(page: &str, about: &Subject, letter: &Letter, is_deep: bool) -> Entry {
    let mut text = format!("{} {}\n", letter.from.name, letter.from.address);
    for people in [&letter.head.recipients, &letter.head.copies] {
        text.push_str(cut(people, LONGEST_PEOPLE));
        text.push('\n');
    }
    for part in &letter.parts {
        text.push_str(&part.name);
        text.push('\n');
    }
    text.push_str(crate::doc::split(&letter.text).0);
    text.push('\n');
    text.push_str(&inside(letter, is_deep));
    text.push('\n');
    text.push_str(&apart(&text));
    let mut open = String::new();
    if text.len() > LONGEST_READ {
        open = format!("\n{GOES_ON}");
    }
    if !is_deep && letter.parts.iter().any(is_document) {
        open = format!("{open}\n{FILE_WAITS}");
    }
    let title = cut(&letter.head.subject, LONGEST_TITLE);
    Entry {
        id: letter.head.id.clone(),
        about: vec![about.clone()],
        title: if title.is_empty() { "–" } else { title }.to_owned(),
        text: format!("{}{open}", cut(&text, LONGEST_READ)),
        path: format!("{page}{}", letter.head.talk),
        changed_at: letter.head.at,
    }
}

fn put(
    me: &Me,
    about: &Subject,
    (sorter, folders): (&Sorter<'_>, &Folders),
    talks: &[String],
    mut fresh: Option<&mut Fresh<'_>>,
) -> Result<()> {
    let mut heads = mailbox::heads(talks)?;
    sorter.meet(&heads)?;
    let is_released = spam::release_known(&heads, sorter, folders)?;
    if sorter.spare_known(&heads)? || is_released {
        heads = mailbox::heads(talks)?;
    }
    let page = connected::page(&me.id, "all")?;
    let written = heads.iter().filter(|head| !head.draft);
    let ids: Vec<String> = written.map(|head| head.id.clone()).collect();
    for some in ids.chunks(mailbox::LETTERS_AT_ONCE) {
        let letters = mailbox::letters(some)?;
        let entries: Vec<Entry> = letters
            .iter()
            .map(|one| entry(&page, about, one, false))
            .collect();
        search::put(&entries)?;
        for letter in letters
            .iter()
            .filter(|one| one.parts.iter().any(is_document))
        {
            work::DELVE.enqueue(&Delving {
                person: me.id.clone(),
                letter: letter.head.id.clone(),
            })?;
        }
        for letter in letters.iter().filter(|one| !me.is(&one.head.address)) {
            subscriptions::note(&me.id, letter)?;
        }
        sorter.sort(&heads, &letters)?;
        if let Some(fresh) = fresh.as_deref_mut() {
            fresh.meet(sorter, &letters);
        }
        acloud::db::save()?;
    }
    fresh.map_or(Ok(()), |fresh| fresh.tell())
}

pub fn step() -> Result<Progress> {
    let me = Me::load()?;
    let folders = Folders::load()?;
    acquaintance::sent(&me.id)?;
    let sorter = Sorter::load(&me, &folders)?;
    let row = prefs::load(&me.id)?;
    let about = subject(row.id);
    let newest = mailbox::newest()?;
    let news = mailbox::news(&row.index_token, NEWS_A_STEP)?;
    if !row.index_token.is_empty() {
        let mut fresh = Fresh::since(row.told, newest, &me, &folders)?;
        put(
            &me,
            &about,
            (&sorter, &folders),
            &news.talks,
            Some(&mut fresh),
        )?;
    }
    if !news.more && newest != row.told {
        prefs::keep_told(row.id, newest)?;
        acloud::db::save()?;
    }
    let mut place = row.index_place.clone();
    let mut complete = row.indexed_all;
    if !complete && !news.more {
        let after = (!place.is_empty()).then_some(place.as_str());
        let page = mailbox::talks(&Narrow::default(), after, TALKS_A_STEP)?;
        let talks = page.talks;
        put(&me, &about, (&sorter, &folders), &talks, None)?;
        complete = page.next.is_none();
        place = page.next.unwrap_or_default();
    }
    let changed =
        news.token != row.index_token || place != row.index_place || complete != row.indexed_all;
    if changed {
        prefs::keep_indexed(row.id, &news.token, &place, complete)?;
    }
    if complete {
        invitation::introduce()?;
    }
    Ok(Progress {
        complete: complete && !news.more,
    })
}

#[cfg(test)]
mod tests {
    use super::apart;

    #[test]
    fn words_glued_by_signs_stand_apart_too() {
        let text = "See Glider_hangar.pdf, red/hangar and https://a.example/dock?x=1 now.";
        assert_eq!(
            apart(text),
            "Glider hangar pdf red hangar https a example dock x 1"
        );
        assert_eq!(apart("-22 lena@example.com"), "22 lena example com");
        assert_eq!(apart("Nothing glued here, really!"), "");
    }
}
