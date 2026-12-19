use acloud_api::{
    AttachRequest, BulkIssuesRequest, BulkResult, CommentRequest, CreateIssueRequest, IssueCreated,
    IssueDetailView, IssueLinkRequest, IssuePatchRequest, MoveIssueRequest, WatchRequest,
};
use acloud_core::Cloud;
use axum::body::Bytes;
use laravel::prelude::*;

use crate::http::Result;
use crate::jobs::RunRules;
use crate::support::Account;
use crate::support::calendar_views::{convert, parse_body};
use crate::support::project_views::{Ability, guard_issue, guard_project, resolve};

const MAX_BULK: usize = 100;

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<(StatusCode, Json<IssueCreated>)> {
    let input: CreateIssueRequest = parse_body(&body)?;
    let me = account.user.id;
    let project = resolve(&cloud, me, &reference).await?;
    guard_project(&cloud, &account, project, Ability::Edit).await?;
    let created = cloud
        .projects
        .create_issue(me, project, &convert(&input)?)
        .await?;
    RunRules {
        issue: created.issue.id,
        event: "created".to_owned(),
    }
    .dispatch()
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(IssueCreated {
            key: created.issue.key,
            id: created.issue.id,
        }),
    ))
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<IssueDetailView>> {
    let input: IssuePatchRequest = parse_body(&body)?;
    guard_issue(&cloud, &account, id, Ability::Edit).await?;
    let detail = cloud
        .projects
        .update_issue(account.user.id, id, &convert(&input)?)
        .await?;

    Ok(Json(convert(&detail)?))
}

pub async fn move_issue(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<IssueDetailView>> {
    let input: MoveIssueRequest = parse_body(&body)?;
    guard_issue(&cloud, &account, id, Ability::Edit).await?;
    let detail = cloud
        .projects
        .move_issue(account.user.id, id, &convert(&input)?)
        .await?;
    if input.status_id.is_some() {
        RunRules {
            issue: id,
            event: "moved".to_owned(),
        }
        .dispatch()
        .await?;
    }
    let detail = cloud
        .projects
        .issue(account.user.id, id)
        .await
        .unwrap_or(detail);

    Ok(Json(convert(&detail)?))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    guard_issue(&cloud, &account, id, Ability::Edit).await?;
    cloud.projects.delete_issue(account.user.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn bulk(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<BulkResult>> {
    let input: BulkIssuesRequest = parse_body(&body)?;
    let me = account.user.id;
    let patch = input
        .patch
        .as_ref()
        .map(convert::<_, acloud_core::projects::IssuePatch>)
        .transpose()?;
    let target = acloud_core::projects::MoveTo {
        status_id: input.status_id,
        sprint_id: input.sprint_id,
        ..Default::default()
    };
    let moves = input.status_id.is_some() || input.sprint_id.is_some();
    let (mut changed, mut failed) = (0, 0);
    for id in input.ids.iter().take(MAX_BULK) {
        let outcome = if input.delete {
            cloud.projects.delete_issue(me, *id).await
        } else {
            let patched = match &patch {
                Some(patch) => cloud
                    .projects
                    .update_issue(me, *id, patch)
                    .await
                    .map(|_| ()),
                None => Ok(()),
            };
            let patched = match (&input.add_label, patched) {
                (Some(label), Ok(())) => cloud.projects.add_label(me, *id, label).await,
                (_, other) => other,
            };
            match (patched, moves) {
                (Ok(()), true) => cloud
                    .projects
                    .move_issue(me, *id, &target)
                    .await
                    .map(|_| ()),
                (other, _) => other,
            }
        };
        if outcome.is_ok() {
            changed += 1
        } else {
            failed += 1
        }
    }

    Ok(Json(BulkResult { changed, failed }))
}

pub async fn comment(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<(StatusCode, Json<IssueDetailView>)> {
    let input: CommentRequest = parse_body(&body)?;
    let me = account.user.id;
    cloud
        .projects
        .add_comment(
            me,
            id,
            &serde_json::to_value(&input.body).map_err(|e| laravel::Error::new(500, e))?,
        )
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(convert(&cloud.projects.issue(me, id).await?)?),
    ))
}

pub async fn edit_comment(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<StatusCode> {
    let input: CommentRequest = parse_body(&body)?;
    let value = serde_json::to_value(&input.body).map_err(|e| laravel::Error::new(500, e))?;
    cloud
        .projects
        .edit_comment(account.user.id, id, &value)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_comment(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    cloud.projects.delete_comment(account.user.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn link(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<(StatusCode, Json<IssueDetailView>)> {
    let input: IssueLinkRequest = parse_body(&body)?;
    let me = account.user.id;
    cloud
        .projects
        .add_link(me, id, &input.issue, &input.kind)
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(convert(&cloud.projects.issue(me, id).await?)?),
    ))
}

pub async fn unlink(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    cloud.projects.remove_link(account.user.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn watch(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<StatusCode> {
    let input: WatchRequest = parse_body(&body)?;
    cloud
        .projects
        .watch(account.user.id, id, input.watching)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn attach(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<(StatusCode, Json<IssueDetailView>)> {
    let input: AttachRequest = parse_body(&body)?;
    let me = account.user.id;
    cloud.projects.attach_file(me, id, input.node_id).await?;

    Ok((
        StatusCode::CREATED,
        Json(convert(&cloud.projects.issue(me, id).await?)?),
    ))
}

pub async fn detach(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    cloud.projects.detach_file(account.user.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}
