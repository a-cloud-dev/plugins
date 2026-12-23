use std::collections::HashSet;

use acloud::prelude::*;

use crate::listing::{self, Listing, PAGE, Row, Sight};
use crate::mailbox::{self, Kind, Narrow};
use crate::people;
use crate::places::Place;
use crate::weight;

const WRITTEN_TO: u32 = 100;

fn written_to(sight: &Sight<'_>) -> Result<HashSet<String>> {
    let sent = sight.folders.of(Kind::Sent)?;
    let narrow = Narrow {
        folder: Some(sent.to_owned()),
        ..Narrow::default()
    };
    let talks = mailbox::talks(&narrow, None, WRITTEN_TO)?.talks;
    let heads = mailbox::heads(&talks)?;
    let sent = heads.iter().filter(|head| head.is_in(sent));
    let people = sent.flat_map(|head| {
        let mut found = people::read(&head.recipients);
        found.append(&mut people::read(&head.copies));
        found
    });
    Ok(people.map(|one| one.address.to_lowercase()).collect())
}

fn named(mut rows: Vec<Row>, section: &str) -> Vec<Row> {
    for row in &mut rows {
        section.clone_into(&mut row.section);
    }
    rows
}

fn first(sight: &Sight<'_>, unread: bool) -> Result<Vec<Row>> {
    let narrow = Narrow {
        unread,
        starred: !unread,
        ..Place::Inbox.narrow(sight.folders)?
    };
    let talks = mailbox::talks(&narrow, None, PAGE)?.talks;
    listing::rows(sight, &talks, &Place::Inbox)
}

fn important(sight: &Sight<'_>) -> Result<Vec<Row>> {
    let mut rows = first(sight, true)?;
    if !rows.is_empty() {
        let known = written_to(sight)?;
        let weighed = weight::all(&sight.me.id)?;
        rows.retain(|row| {
            let address = row.address.to_lowercase();
            let is_known = known.contains(&address);
            weighed.get(&address).copied().unwrap_or(is_known)
        });
    }
    Ok(rows)
}

fn top(sight: &Sight<'_>, layout: &str) -> Result<Vec<Row>> {
    if layout != "priority" {
        return Ok(named(first(sight, layout == "unread")?, layout));
    }
    let mut rows = named(important(sight)?, "important");
    let shown: HashSet<String> = rows.iter().map(|row| row.id.clone()).collect();
    let mut starred = named(first(sight, false)?, "starred");
    starred.retain(|row| !shown.contains(&row.id));
    rows.append(&mut starred);
    Ok(rows)
}

pub fn load(sight: &Sight<'_>, layout: &str, after: Option<&str>) -> Result<Listing> {
    let mut top = top(sight, layout)?;
    let narrow = Place::Inbox.narrow(sight.folders)?;
    let shown: HashSet<String> = top.iter().map(|row| row.id.clone()).collect();
    let mut list = listing::sifted(sight, &narrow, after, |row, _| !shown.contains(&row.id))?;
    list.rows = named(list.rows, "rest");
    if after.is_none() {
        top.append(&mut list.rows);
        list.rows = top;
    }
    Ok(list)
}
