use acloud_api::{WikiHome, WikiPageHit, WikiSpaceView};
use acloud_core::Cloud;
use acloud_core::wiki::HitFilter;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::Result;
use crate::http::handlers::wiki_input::LocaleInput;
use crate::support::{Account, wiki_views as views};

const RECENT: i64 = 8;
const HITS: i64 = 50;

#[laravel::query]
pub struct SpaceQuery {
    #[default]
    q: String,
}

#[laravel::query]
pub struct SearchQuery {
    #[default]
    q: String,
    space: Option<i64>,
    label: Option<String>,
    author: Option<i64>,
    days: Option<i64>,
}

pub async fn home(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let wiki = &cloud.wiki;
    let (spaces, visited, updated, starred) = tokio::try_join!(
        wiki.spaces(me, "", false),
        wiki.recently_visited(me, RECENT),
        wiki.recently_updated(me, RECENT),
        wiki.starred_pages(me),
    )?;
    let home = WikiHome {
        spaces: spaces.iter().map(views::space).collect(),
        visited: visited.into_iter().map(views::recent).collect(),
        updated: updated.into_iter().map(views::recent).collect(),
        starred: starred.into_iter().map(views::recent).collect(),
    };

    Ok(inertia::render("wiki/Home", props! { home }))
}

pub async fn spaces(
    Authenticated(account): Authenticated<Account>,
    Query(term): Query<SpaceQuery>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let query = term.q.trim().to_owned();
    let (raw_spaces, raw_archived) = tokio::try_join!(
        cloud.wiki.spaces(me, &query, false),
        cloud.wiki.spaces(me, &query, true),
    )?;
    let spaces: Vec<WikiSpaceView> = raw_spaces.iter().map(views::space).collect();
    let archived: Vec<WikiSpaceView> = raw_archived.iter().map(views::space).collect();

    Ok(inertia::render(
        "wiki/Spaces",
        props! { spaces, archived, query },
    ))
}

pub async fn space(
    Authenticated(account): Authenticated<Account>,
    Params(key): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<Redirect> {
    let found = cloud.wiki.space_by_key(account.user.id, &key).await?;
    let target = match found.home_page_id {
        Some(page) => format!("/wiki/pages/{page}"),
        None => "/wiki/spaces".to_owned(),
    };

    Ok(Redirect::to(&target))
}

pub async fn personal(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<LocaleInput>,
) -> Result<Redirect> {
    let found = cloud
        .wiki
        .personal_space(account.user.id, &input.locale)
        .await?;

    Ok(Redirect::to(format!("/wiki/spaces/{}", found.key)))
}

pub async fn search(
    Authenticated(account): Authenticated<Account>,
    Query(term): Query<SearchQuery>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let query = term.q.trim().to_owned();
    let filter = HitFilter {
        space_id: term.space,
        label: term.label.clone().filter(|label| !label.is_empty()),
        author_id: term.author,
        since: term
            .days
            .map(|days| acloud_core::secret::unix_now() - days * 86_400),
    };
    let hits: Vec<WikiPageHit> = cloud
        .wiki
        .search(me, &query, &filter, HITS)
        .await?
        .into_iter()
        .map(views::hit)
        .collect();
    let spaces: Vec<WikiSpaceView> = cloud
        .wiki
        .spaces(me, "", false)
        .await?
        .iter()
        .map(views::space)
        .collect();
    let label = term.label.unwrap_or_default();
    let space = term.space;
    let days = term.days;

    Ok(inertia::render(
        "wiki/Search",
        props! { query, hits, spaces, label, space, days },
    ))
}
