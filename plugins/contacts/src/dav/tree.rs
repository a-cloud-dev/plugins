use acloud::blobs::Blob;
use acloud_dav::xml::Element;
use acloud_dav::{
    Answer, Change, Changes, Entry, File, Name, Refusal, Results, Saved, Transfer, Tree, Value,
    When,
};

use super::books::{Book, Library};
use super::entries::{self, ADDRESS_DATA, CONTENT_TYPE};
use super::filters::{self, Wanted};
use super::{large, write};
use crate::shelf::{self, Head};

const AT_ONCE: u32 = 900;

pub struct Contacts {
    pub account: String,
}

pub fn take(name: &str) -> Answer<Book> {
    Library::open()?.take(name)
}

/// The card as its book lists it, with its text to be read when asked for.
fn card(head: &Head) -> Entry {
    entries::card(head).later(ADDRESS_DATA)
}

fn named(folder: &[&str], names: &[&str]) -> Answer<(Book, Vec<Head>)> {
    let [name] = folder else {
        return Err(Refusal::not_found());
    };
    let book = take(name)?;
    let names: Vec<String> = names.iter().map(|one| (*one).to_owned()).collect();
    let heads = shelf::named(&book.shelf, &names)?;
    Ok((book, heads))
}

fn query(book: &Book, wanted: &Wanted, limit: Option<usize>, results: &mut Results) -> Answer<()> {
    let mut room = limit.unwrap_or(usize::MAX);
    let term = wanted.term();
    let mut after = Some(0);
    while let Some(turn) = after {
        let (mut heads, next) = shelf::holding(&book.shelf, &term, turn)?;
        if !wanted.is_everything() {
            let read = shelf::read(heads)?.into_iter();
            let holding = read.filter(|(_, data)| wanted.is_met(data));
            heads = holding.map(|(head, _)| head).collect();
        }
        let is_over = heads.len() > room;
        heads.truncate(room);
        room -= heads.len();
        results.push(heads.iter().map(card).collect())?;
        if is_over {
            results.cut_short();
            break;
        }
        after = next;
    }
    Ok(())
}

impl Tree for Contacts {
    fn folder(&self, path: &[&str]) -> Answer<Entry> {
        match path {
            [] => Ok(entries::home(&self.account)),
            [name] => Ok(entries::book(&take(name)?, &self.account)),
            _ => Err(Refusal::not_found()),
        }
    }

    fn children(&self, path: &[&str]) -> Answer<Vec<Entry>> {
        let name = match path {
            [] => {
                let books = Library::open()?.0;
                return Ok(books
                    .iter()
                    .map(|book| entries::book(book, &self.account))
                    .collect());
            }
            [name] => name,
            _ => return Ok(Vec::new()),
        };
        let book = take(name)?;
        let (mut found, mut token, mut more) = (Vec::new(), None, true);
        while more {
            let round = shelf::changes(&book.shelf, token.as_deref(), AT_ONCE)?;
            let round = round.ok_or_else(|| Refusal::conflict("The address book changed"))?;
            found.extend(round.heads.iter().map(entries::card));
            (token, more) = (Some(round.token), round.more);
        }
        Ok(found)
    }

    fn several(&self, folder: &[&str], names: &[&str]) -> Answer<Vec<Entry>> {
        Ok(named(folder, names)?.1.iter().map(card).collect())
    }

    fn values(
        &self,
        folder: &[&str],
        names: &[&str],
        _asked: &[Name],
    ) -> Answer<Vec<(String, Name, Value)>> {
        let heads = named(folder, names)?.1;
        let read = shelf::read(heads)?.into_iter();
        Ok(read
            .map(|(head, data)| (head.uri, ADDRESS_DATA, Value::Text(data)))
            .collect())
    }

    fn get(&self, path: &[&str]) -> Answer<File> {
        let [book, name] = path else {
            return Err(write::outside(path));
        };
        let (_, mut heads) = named(&[book], &[name])?;
        let head = heads.pop().ok_or_else(Refusal::not_found)?;
        let changed = head.changed;
        let read = shelf::read(vec![head])?.pop();
        let (head, data) = read.ok_or_else(Refusal::not_found)?;
        Ok(File::new(CONTENT_TYPE, head.etag, data).modified(changed))
    }

    fn changes(
        &self,
        folder: &[&str],
        since: Option<&str>,
        most: usize,
    ) -> Answer<Option<Changes>> {
        let [name] = folder else {
            return Err(Refusal::not_allowed("Reports run on an address book"));
        };
        let book = take(name)?;
        let most = u32::try_from(most).unwrap_or(AT_ONCE).min(AT_ONCE);
        let round = shelf::changes(&book.shelf, since, most)?;
        Ok(round.map(|round| Changes {
            changed: round.heads.iter().map(card).collect(),
            gone: round.gone,
            token: round.token,
            more: round.more,
        }))
    }

    fn report(&self, folder: &[&str], question: &Element, results: &mut Results) -> Answer<()> {
        let [name] = folder else {
            return Err(Refusal::not_allowed("Reports run on an address book"));
        };
        let (wanted, limit) = filters::read(question)?;
        query(&take(name)?, &wanted, limit, results)
    }

    fn put(&self, path: &[&str], body: &[u8], when: When) -> Answer<Saved> {
        write::put(path, body, when)
    }

    fn delete(&self, path: &[&str], when: When) -> Answer<()> {
        write::delete(path, when)
    }

    fn transfer(&self, from: &[&str], to: &[&str], how: Transfer) -> Answer<Saved> {
        write::transfer(from, to, how)
    }

    fn make(&self, _method: &str, path: &[&str], changes: &[Change<'_>]) -> Answer<()> {
        write::make(path, changes)
    }

    fn change(&self, path: &[&str], changes: &[Change<'_>]) -> Answer<Vec<bool>> {
        write::change(path, changes)
    }

    fn large(&self, blob: &Blob) -> Answer<()> {
        Ok(large::keep(blob)?)
    }
}
