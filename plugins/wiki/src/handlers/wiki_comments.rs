use acloud_core::Cloud;
use acloud_core::wiki::NewComment;
use laravel::prelude::*;

use crate::http::Result;
use crate::http::handlers::wiki_input::{CommentInput, CommentUpdateInput};
use crate::support::Account;

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(page): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<CommentInput>,
) -> Result<Redirect> {
    let comment = NewComment {
        parent_id: input.parent_id,
        body: input.body,
        anchor: input.anchor,
    };
    cloud
        .wiki
        .add_comment(account.user.id, page, &comment)
        .await?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<CommentUpdateInput>,
) -> Result<Redirect> {
    let me = account.user.id;
    if let Some(text) = &input.body {
        cloud.wiki.edit_comment(me, id, text).await?;
    }
    if let Some(resolved) = input.resolved {
        cloud.wiki.resolve_comment(me, id, resolved).await?;
    }

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<Redirect> {
    cloud.wiki.delete_comment(account.user.id, id).await?;

    Ok(Redirect::back())
}
