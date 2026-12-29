use std::collections::BTreeSet;
use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;

use crate::access::Access;
use crate::digest;
use crate::frame::Frame;
use crate::home::{self, Recent, Row, shown};
use crate::language::refuse;
use crate::names::{Names, PersonRef};
use crate::part::Turn;
use crate::tables::Follow;
use crate::tasks::{self, TaskFilter, TaskRow};
use crate::wanted::when;

const MOST_FOLLOWED: i64 = 200;
const MOST_ROWS: i64 = 8;
const MONTH: Duration = Duration::from_secs(30 * 86_400);
const FORTNIGHT: Duration = Duration::from_secs(14 * 86_400);

#[data]
pub struct FeedInput {
    #[serde(default)]
    pub show: String,
}

#[acloud::view]
pub struct Home {
    pub frame: Frame,
    pub tasks: Vec<TaskRow>,
    pub visited: Vec<Recent>,
    pub starred: Vec<Recent>,
    pub show: String,
    pub feed: Vec<Recent>,
    pub followed: Vec<PersonRef>,
    pub daily: bool,
    pub begun: bool,
    pub drafts: Vec<Recent>,
    pub me: String,
}

pub fn overview(access: &Access, show: &str) -> Result<Home> {
    let (show, feed, followed) = match show {
        "following" => (show, by_followed(access)?, followed(access.me())?),
        "popular" => (show, popular(access)?, Vec::new()),
        _ => ("news", home::news(access, MOST_ROWS)?, Vec::new()),
    };
    Ok(Home {
        frame: Frame::plain(access)?,
        tasks: when("tasks", || {
            tasks::list(access, &TaskFilter::default(), Turn::first(6))
        })?,
        visited: when("visited", || {
            home::shown(home::visited(access, Turn::first(6))?)
        })?,
        starred: when("starred", || {
            home::shown(home::starred(access, Turn::first(9))?)
        })?,
        show: show.to_owned(),
        feed,
        followed,
        daily: digest::is_on(access.me())?,
        begun: home::is_begun(access)?,
        drafts: when("drafts", || {
            home::shown(home::drafts(access, Turn::first(9))?)
        })?,
        me: access.me().to_owned(),
    })
}

fn by_followed(access: &Access) -> Result<Vec<Recent>> {
    let rows: Vec<Row> = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, s.name, s.id, p.edited_at, p.editor, 0::bigint
             FROM wiki_page p JOIN space s ON s.id = p.space
             WHERE p.state = 'current' AND p.published IS NOT NULL AND s.archived_at IS NULL
               AND p.edited_at > $6 AND p.editor IN (SELECT f.other FROM follow f WHERE f.person = $1)
               AND NOT EXISTS (
                   SELECT 1 FROM page_version o WHERE o.page = p.id AND o.number = p.published AND o.summary = 'imported:')
               AND ",
            crate::may_see!(),
            " ORDER BY p.edited_at DESC, p.id DESC LIMIT $5"
        ))
        .bind(MOST_ROWS)
        .bind(Timestamp::now().minus(MONTH))
        .rows()?;
    shown(rows)
}

fn popular(access: &Access) -> Result<Vec<Recent>> {
    let rows: Vec<Row> = access
        .ask(crate::visible_with!(
            "lively AS MATERIALIZED (
                 SELECT page, person FROM reaction WHERE created_at > $6
                 UNION SELECT page, author FROM comment WHERE created_at > $6 AND origin IS NULL AND deleted_at IS NULL)
             SELECT p.id, p.title, p.emoji, s.name, s.id, p.edited_at, p.editor, 0::bigint
             FROM lively JOIN wiki_page p ON p.id = lively.page JOIN space s ON s.id = p.space
             WHERE p.state = 'current' AND p.published IS NOT NULL AND s.archived_at IS NULL
               AND lively.person <> p.owner AND ",
            crate::may_see!(),
            " GROUP BY p.id, p.title, p.emoji, s.name, s.id, p.edited_at, p.editor
             ORDER BY count(*) DESC, p.edited_at DESC, p.id DESC LIMIT $5"
        ))
        .bind(MOST_ROWS)
        .bind(Timestamp::now().minus(FORTNIGHT))
        .rows()?;
    shown(rows)
}

fn followed(me: &str) -> Result<Vec<PersonRef>> {
    let rows: Vec<(String,)> =
        statement("SELECT other FROM follow WHERE person = $1 ORDER BY id LIMIT 200")
            .bind(me.to_owned())
            .rows()?;
    let ids: Vec<String> = rows.into_iter().map(|(other,)| other).collect();
    let names = Names::of(&ids)?;
    let mut people: Vec<PersonRef> = ids.iter().map(|id| names.person(id)).collect();
    people.sort_by_key(|person| person.name.to_lowercase());
    Ok(people)
}

pub fn followers(person: &str) -> Result<BTreeSet<String>> {
    let rows: Vec<(String,)> =
        statement("SELECT person FROM follow WHERE other = $1 ORDER BY id LIMIT 5000")
            .bind(person.to_owned())
            .rows()?;
    Ok(rows.into_iter().map(|(follower,)| follower).collect())
}

pub fn follow(access: &Access, other: &str, on: bool) -> Result<()> {
    let me = access.me().to_owned();
    if !on {
        statement("DELETE FROM follow WHERE person = $1 AND other = $2")
            .bind(me)
            .bind(other.to_owned())
            .execute()?;
        return Ok(());
    }
    if other == me || acloud::people(&[other.to_owned()])?.is_empty() {
        return Err(Error::not_found());
    }
    if Follow::query().filter(Follow::PERSON.eq(&me)).count()? >= MOST_FOLLOWED {
        return Err(refuse(
            "Follow at most 200 people",
            "Folge höchstens 200 Personen",
        ));
    }
    statement("INSERT INTO follow (person, other) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(me)
        .bind(other.to_owned())
        .execute()?;
    Ok(())
}
