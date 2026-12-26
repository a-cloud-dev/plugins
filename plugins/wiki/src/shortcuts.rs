use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::language::refuse;
use crate::live;
use crate::tables::WikiPage;

const MOST: usize = 20;
const BEHIND: i32 = 100;

const MOST_LETTERS: usize = 2_000;
const MOST_TITLE: usize = 80;

#[derive(Table)]
#[table(unique(space, page))]
pub struct Shortcut {
    pub id: Id,
    #[references(Space, on_delete = cascade)]
    pub space: Id,
    #[references(WikiPage, on_delete = cascade)]
    #[index]
    pub page: Option<Id>,
    pub position: i32,
    pub address: Option<String>,
    pub title: Option<String>,
}

#[data]
pub struct ShortcutInput {
    pub on: bool,
}

#[data]
pub struct PlaceInput {
    pub before: Option<Id>,
}

#[data]
#[derive(Clone)]
pub struct Link {
    pub title: String,
    pub address: String,
}

#[data]
#[derive(Clone, Debug, Default)]
pub struct PlacedLink {
    pub title: String,
    pub address: String,
    pub at: i32,
}

#[data]
#[derive(Clone)]
pub struct ShortcutView {
    pub id: Id,
    pub page: Option<Id>,
    pub title: String,
    pub emoji: String,
    pub address: Option<String>,
}

type ShortcutRow = (Id, Option<Id>, String, String, Option<String>);

pub fn list(access: &Access, space: Id) -> Result<Vec<ShortcutView>> {
    let rows: Vec<ShortcutRow> = access
        .ask(crate::visible!(
            "SELECT c.id, p.id, COALESCE(p.title, c.title, ''), COALESCE(p.emoji, ''), c.address
             FROM shortcut c LEFT JOIN wiki_page p ON p.id = c.page
             WHERE c.space = $5 AND (c.page IS NULL OR p.published IS NOT NULL AND p.state = 'current' AND ",
            crate::may_see!(),
            ") ORDER BY c.position, c.id"
        ))
        .bind(space)
        .rows()?;
    let shown = rows.into_iter();
    let shown = shown.map(|(id, page, title, emoji, address)| ShortcutView {
        id,
        page,
        title,
        emoji,
        address,
    });
    Ok(shown.collect())
}

fn all(space: Id) -> Result<Vec<(Id, Option<Id>)>> {
    statement("SELECT id, page FROM shortcut WHERE space = $1 ORDER BY position, id")
        .bind(space)
        .rows()
}

fn check(access: &Access, page: Id) -> Result<()> {
    let found = access.page(page, Role::View)?;
    found.require_current()?;
    if found.page.published.is_none() {
        return Err(refuse(
            "Publish the page first",
            "Veröffentliche die Seite zuerst",
        ));
    }
    Ok(())
}

fn add(space: Id, page: Option<Id>, link: Option<Link>) -> Result<()> {
    let held = all(space)?.len();
    if held >= MOST {
        return Err(refuse(
            "A space has at most 20 shortcuts",
            "Ein Bereich hat höchstens 20 Schnelllinks",
        ));
    }
    let (title, address) = link.map(|link| (link.title, link.address)).unzip();
    Shortcut::insert(NewShortcut {
        space,
        page,
        position: BEHIND,
        address,
        title,
    })?;
    settle(space, &all(space)?)
}

pub fn set(access: &Access, space: Id, page: Id, input: &ShortcutInput) -> Result<()> {
    access.require_open_space(space, Role::Admin)?;
    let held = all(space)?;
    let known = held.iter().find(|(_, held)| *held == Some(page));
    match (known, input.on) {
        (None, true) => {
            check(access, page)?;
            add(space, Some(page), None)?;
        }
        (Some((id, _)), on) => {
            take(space, *id)?;
            if on {
                add(space, Some(page), None)?;
            }
        }
        (None, false) => {}
    }
    live::tree_changed(space)
}

fn whole(address: &str) -> Option<String> {
    let address = address.trim();
    let is_mail = address.starts_with("mailto:");
    let address = match address.contains("://") || is_mail {
        true => address.to_owned(),
        false => format!("https://{address}"),
    };
    let rest = ["https://", "mailto:"]
        .iter()
        .find_map(|start| address.strip_prefix(start))?;
    let is_plain = !rest.is_empty()
        && !rest.starts_with(['/', '?', '#', '@'])
        && !rest.chars().any(|c| c.is_whitespace() || c.is_control());
    let is_known = !is_mail || rest.contains('@');
    (is_plain && is_known && address.len() <= MOST_LETTERS).then_some(address)
}

fn tidy(link: &Link) -> Result<Link> {
    let Some(address) = whole(&link.address) else {
        return Err(refuse(
            "Enter an address that starts with https:// or mailto:",
            "Gib eine Adresse ein, die mit https:// oder mailto: beginnt",
        ));
    };
    let title = link.title.split_whitespace().collect::<Vec<_>>().join(" ");
    let title = match title.is_empty() {
        true => address.trim_start_matches("https://"),
        false => title.as_str(),
    };
    let title = title.chars().take(MOST_TITLE).collect();
    Ok(Link { title, address })
}

pub fn add_link(access: &Access, space: Id, link: &Link) -> Result<()> {
    access.require_open_space(space, Role::Admin)?;
    add(space, None, Some(tidy(link)?))?;
    live::tree_changed(space)
}

pub fn place(access: &Access, space: Id, id: Id, input: &PlaceInput) -> Result<()> {
    access.require_open_space(space, Role::Admin)?;
    let mut held = all(space)?;
    let at = held.iter().position(|(one, _)| *one == id);
    let moved = held.remove(at.ok_or_else(Error::not_found)?);
    let next = held.iter().position(|(one, _)| Some(*one) == input.before);
    held.insert(next.unwrap_or(held.len()), moved);
    settle(space, &held)?;
    live::tree_changed(space)
}

pub fn remove(access: &Access, space: Id, id: Id) -> Result<()> {
    access.require_open_space(space, Role::Admin)?;
    take(space, id)?;
    live::tree_changed(space)
}

fn take(space: Id, id: Id) -> Result<()> {
    statement("DELETE FROM shortcut WHERE space = $1 AND id = $2")
        .bind(space)
        .bind(id)
        .execute()?;
    Ok(())
}

fn settle(space: Id, held: &[(Id, Option<Id>)]) -> Result<()> {
    for (at, (id, _)) in held.iter().enumerate() {
        statement("UPDATE shortcut SET position = $3 WHERE space = $1 AND id = $2")
            .bind(space)
            .bind(*id)
            .bind(i32::try_from(at)?)
            .execute()?;
    }
    Ok(())
}

pub fn place_of(space: Id, page: Id) -> Result<Option<i32>> {
    let place = all(space)?.iter().position(|(_, one)| *one == Some(page));
    Ok(place.map(i32::try_from).transpose()?)
}

pub fn links_of(space: Id) -> Result<Vec<PlacedLink>> {
    let found = Shortcut::query()
        .filter(Shortcut::SPACE.eq(space))
        .order_by(Shortcut::POSITION)
        .all()?;
    let links = found.into_iter().zip(0..).filter_map(|(one, at)| {
        let (title, address) = one.title.zip(one.address)?;
        Some(PlacedLink { title, address, at })
    });
    Ok(links.collect())
}

fn room_for(access: &Access, space: Id) -> Result<bool> {
    let is_admin = access.require_open_space(space, Role::Admin).is_ok();
    Ok(is_admin && all(space)?.len() < MOST)
}

fn behind(place: i32) -> i32 {
    BEHIND + place.clamp(0, BEHIND)
}

pub fn bring_links(access: &Access, space: Id, links: &[PlacedLink]) -> Result<()> {
    for PlacedLink { title, address, at } in links {
        let (title, address) = (title.clone(), address.clone());
        let Ok(link) = tidy(&Link { title, address }) else {
            continue;
        };
        let known = links_of(space)?;
        let is_new = known.iter().all(|one| one.address != link.address);
        if is_new && room_for(access, space)? {
            Shortcut::insert(NewShortcut {
                space,
                page: None,
                position: behind(*at),
                address: Some(link.address),
                title: Some(link.title),
            })?;
        }
    }
    Ok(())
}

pub fn bring_in(access: &Access, page: &WikiPage, place: Option<i32>) -> Result<()> {
    let Some(place) = place else {
        return Ok(());
    };
    if !room_for(access, page.space)? {
        return Ok(());
    }
    statement(
        "INSERT INTO shortcut (space, page, position) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
    )
    .bind(page.space)
    .bind(page.id)
    .bind(behind(place))
    .execute()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::whole;

    #[test]
    fn an_address_leads_to_the_web_or_to_a_mailbox_and_nowhere_else() {
        let given = |address: &str| whole(address).unwrap_or_default();
        assert_eq!(given(" example.org/tides "), "https://example.org/tides");
        assert_eq!(given("https://example.org"), "https://example.org");
        assert_eq!(given("mailto:crew@example.org"), "mailto:crew@example.org");
        for bad in [
            "",
            "https://",
            "http://example.org",
            "javascript://example.org/%0Aalert(1)",
            "https:///etc",
            "https://a b",
            "mailto:crew",
            "ftp://example.org",
        ] {
            assert_eq!(whole(bad), None, "{bad}");
        }
    }
}
