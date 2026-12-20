use acloud_api::{WikiComment, WikiNode, WikiTemplate, WikiTrashEntry, WikiVersionView};
use acloud_core::Cloud;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::Result;
use crate::support::{Account, wiki_views as views};

async fn frame(
    cloud: &Cloud,
    me: i64,
    page: i64,
    space_id: i64,
) -> Result<(acloud_api::WikiSpaceView, Vec<WikiNode>, Vec<WikiNode>)> {
    let (space, tree, crumbs) = tokio::try_join!(
        cloud.wiki.space(me, space_id),
        cloud.wiki.open_tree(me, space_id, Some(page)),
        cloud.wiki.ancestors(me, page),
    )?;
    Ok((
        views::space(&space),
        views::nodes(&tree),
        views::nodes(&crumbs),
    ))
}

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let found = cloud.wiki.page(me, id).await?;
    let visit = async {
        if found.published {
            cloud.wiki.record_visit(me, id).await?;
        }
        Ok::<(), crate::http::Failure>(())
    };
    let comments_fut = async {
        Ok::<Vec<WikiComment>, crate::http::Failure>(
            cloud
                .wiki
                .comments(me, id)
                .await?
                .into_iter()
                .map(views::comment)
                .collect(),
        )
    };
    let ((), (space, tree, crumbs), comments) =
        tokio::try_join!(visit, frame(&cloud, me, id, found.space_id), comments_fut)?;
    let page = views::page(found);

    Ok(inertia::render(
        "wiki/Page",
        props! { page, space, tree, crumbs, comments },
    ))
}

pub async fn edit(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let (raw_draft, found) =
        tokio::try_join!(cloud.wiki.edit_state(me, id), cloud.wiki.page(me, id))?;
    let draft = views::draft(raw_draft);
    let (space, tree, crumbs) = frame(&cloud, me, id, found.space_id).await?;
    let page = views::page(found);

    Ok(inertia::render(
        "wiki/Edit",
        props! { page, space, draft, tree, crumbs },
    ))
}

pub async fn history(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let found = cloud.wiki.page(me, id).await?;
    let versions_fut = async {
        Ok::<Vec<WikiVersionView>, crate::http::Failure>(
            cloud
                .wiki
                .versions(me, id)
                .await?
                .iter()
                .map(views::version)
                .collect(),
        )
    };
    let ((space, tree, crumbs), versions) =
        tokio::try_join!(frame(&cloud, me, id, found.space_id), versions_fut)?;
    let page = views::page(found);

    Ok(inertia::render(
        "wiki/History",
        props! { page, space, versions, tree, crumbs },
    ))
}

pub async fn settings(
    Authenticated(account): Authenticated<Account>,
    Params(key): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let found = cloud.wiki.space_by_key(me, &key).await?;
    let grants = cloud.wiki.space_grants(me, found.id).await?;
    let templates: Vec<WikiTemplate> = cloud
        .wiki
        .templates(me, found.id, "en")
        .await?
        .into_iter()
        .filter(|template| template.custom)
        .map(views::template)
        .collect();
    let space = views::space(&found);
    let grants: Vec<_> = grants.iter().map(views::grant).collect();

    Ok(inertia::render(
        "wiki/SpaceSettings",
        props! { space, grants, templates },
    ))
}

pub async fn trash(
    Authenticated(account): Authenticated<Account>,
    Params(key): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let found = cloud.wiki.space_by_key(me, &key).await?;
    let entries = |rows: Vec<acloud_core::wiki::TrashEntry>| -> Vec<WikiTrashEntry> {
        rows.into_iter().map(views::trash).collect()
    };
    let trashed = entries(cloud.wiki.removed_pages(me, found.id, "trashed").await?);
    let archived = entries(cloud.wiki.removed_pages(me, found.id, "archived").await?);
    let tree = views::nodes(&cloud.wiki.children(me, found.id, None).await?);
    let space = views::space(&found);

    Ok(inertia::render(
        "wiki/Trash",
        props! { space, trashed, archived, tree },
    ))
}
