use acloud_api::{NewProjectRuleRequest, ProjectRuleView};
use acloud_core::Cloud;
use acloud_core::projects::NewRule;
use axum::body::Bytes;
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;
use crate::support::calendar_views::{convert, parse_body};
use crate::support::project_views::{Ability, guard_project, resolve};

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<Json<Vec<ProjectRuleView>>> {
    let me = account.user.id;
    let project = resolve(&cloud, me, &reference).await?;
    guard_project(&cloud, &account, project, Ability::Administer).await?;

    Ok(Json(convert(&cloud.projects.rules(me, project).await?)?))
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<(StatusCode, Json<ProjectRuleView>)> {
    let input: NewProjectRuleRequest = parse_body(&body)?;
    let me = account.user.id;
    let project = resolve(&cloud, me, &reference).await?;
    guard_project(&cloud, &account, project, Ability::Administer).await?;
    let rule = cloud
        .projects
        .add_rule(
            me,
            project,
            &NewRule {
                name: input.name,
                event: input.event,
                to_status_id: input.to_status_id,
                action: input.action,
                argument: input.argument,
            },
        )
        .await?;

    Ok((StatusCode::CREATED, Json(convert(&rule)?)))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    cloud.projects.delete_rule(account.user.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}
