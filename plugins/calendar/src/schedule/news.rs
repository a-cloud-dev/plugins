use acloud::Subject;
use acloud::notifications::Notification;
use acloud::prelude::*;

use super::compare::content_differs;
use super::read::tree;
use crate::around;
use crate::store::{self, Calendar, Facts, News, Outcome};

fn news(old: Option<&str>, new: Option<&str>) -> Option<News> {
    match (old, new) {
        (None, Some(_)) => Some(News::Added),
        (Some(_), None) => Some(News::Removed),
        (Some(old), Some(new)) => {
            let (old, new) = (tree(Some(old))?, tree(Some(new))?);
            content_differs(&old, &new).then_some(News::Changed)
        }
        (None, None) => None,
    }
}

fn send(calendar: &Calendar, news: News, facts: &Facts, people: &[String]) -> Result<()> {
    if people.is_empty() {
        return Ok(());
    }
    let (kind, path) = match news {
        News::Added => ("added", around::path_of(facts)),
        News::Removed => ("removed", "/".to_owned()),
        News::Changed | News::Answered => ("edited", around::path_of(facts)),
    };
    Notification::new(kind, Subject::new("calendar", calendar.id), path)
        .argument("who", me()?.name)
        .argument("title", &facts.title)
        .argument("calendar", &calendar.title)
        .key(format!("news-{}-{}", calendar.id, facts.uid))
        .send(people)
        .map(drop)
}

pub fn tell_others(calendar: &Calendar, news: News, facts: &Facts) -> Outcome<()> {
    let me = me()?.id;
    let mut people = store::watchers(calendar, news, facts.class)?;
    people.retain(|person| *person != me);
    Ok(send(calendar, news, facts, &people)?)
}

pub fn tell(calendar: &Calendar, old: Option<&str>, new: Option<&str>) -> Outcome<()> {
    let Some((news, data)) = news(old, new).zip(new.or(old)) else {
        return Ok(());
    };
    let facts = store::facts(data)?;
    if facts.kind != "VEVENT" {
        return Ok(());
    }
    let owner = &calendar.owner;
    if *owner != me()?.id && store::watched_by(calendar, owner)?.has(news) {
        send(calendar, news, &facts, std::slice::from_ref(owner))?;
    }
    tell_others(calendar, news, &facts)
}
