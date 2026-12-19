use acloud_api::{
    CreateProjectRequest, CreateSprintRequest, MemberCandidates, MemberGroup, MentionPerson,
    ProjectConfigChange, ProjectConfigView, ProjectMemberRequest, ProjectMemberView,
    ProjectStarRequest, ProjectView, SprintView, UpdateProjectRequest,
};
use acloud_core::Cloud;
use acloud_core::projects::Role;
use axum::body::Bytes;
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;
use crate::support::calendar_views::{convert, parse_body};
use crate::support::project_views::{Ability, guard_project, resolve};

#[laravel::query]
pub struct Term {
    #[default]
    q: String,
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<(StatusCode, Json<ProjectView>)> {
    let input: CreateProjectRequest = parse_body(&body)?;
    let created = cloud
        .projects
        .create(account.user.id, &convert(&input)?)
        .await?;

    Ok((StatusCode::CREATED, Json(convert(&created)?)))
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<ProjectView>> {
    let input: UpdateProjectRequest = parse_body(&body)?;
    let id = resolve(&cloud, account.user.id, &reference).await?;
    guard_project(&cloud, &account, id, Ability::Edit).await?;
    let updated = cloud
        .projects
        .update_project(account.user.id, id, &convert(&input)?)
        .await?;

    Ok(Json(convert(&updated)?))
}

pub async fn star(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<StatusCode> {
    let input: ProjectStarRequest = parse_body(&body)?;
    let id = resolve(&cloud, account.user.id, &reference).await?;
    cloud
        .projects
        .star(account.user.id, id, input.starred)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn set_member(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<Vec<ProjectMemberView>>> {
    let input: ProjectMemberRequest = parse_body(&body)?;
    let me = account.user.id;
    let id = resolve(&cloud, me, &reference).await?;
    guard_project(&cloud, &account, id, Ability::Administer).await?;
    let role = Role::parse(&input.role)?;
    cloud
        .projects
        .set_member(me, id, input.user_id, input.group_id, role)
        .await?;

    Ok(Json(convert(&cloud.projects.members(me, id).await?)?))
}

pub async fn remove_member(
    Authenticated(account): Authenticated<Account>,
    Params((reference, member)): Params<(String, i64)>,
    cloud: Inject<Cloud>,
) -> Result<Json<Vec<ProjectMemberView>>> {
    let me = account.user.id;
    let id = resolve(&cloud, me, &reference).await?;
    guard_project(&cloud, &account, id, Ability::Administer).await?;
    cloud.projects.remove_member(me, id, member).await?;

    Ok(Json(convert(&cloud.projects.members(me, id).await?)?))
}

pub async fn configure(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<ProjectConfigView>> {
    let change: ProjectConfigChange = parse_body(&body)?;
    let me = account.user.id;
    let id = resolve(&cloud, me, &reference).await?;
    guard_project(&cloud, &account, id, Ability::Administer).await?;
    let config = cloud
        .projects
        .change_config(me, id, &convert(&change)?)
        .await?;

    Ok(Json(convert(&config)?))
}

pub async fn people(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    Query(term): Query<Term>,
    cloud: Inject<Cloud>,
) -> Result<Json<Vec<MentionPerson>>> {
    let me = account.user.id;
    let id = resolve(&cloud, me, &reference).await?;
    let found = cloud.projects.mentionable(me, id, &term.q).await?;

    Ok(Json(
        found
            .into_iter()
            .map(|(id, username, display_name)| MentionPerson {
                id,
                username,
                display_name,
            })
            .collect(),
    ))
}

pub async fn create_sprint(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<(StatusCode, Json<SprintView>)> {
    let input: CreateSprintRequest = parse_body(&body)?;
    let me = account.user.id;
    let id = resolve(&cloud, me, &reference).await?;
    guard_project(&cloud, &account, id, Ability::Edit).await?;
    let sprint = cloud
        .projects
        .create_sprint(me, id, input.name.as_deref())
        .await?;

    Ok((StatusCode::CREATED, Json(convert(&sprint)?)))
}

pub async fn config(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<Json<ProjectConfigView>> {
    let me = account.user.id;
    let id = resolve(&cloud, me, &reference).await?;

    Ok(Json(convert(&cloud.projects.config(me, id).await?)?))
}

pub async fn candidates(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    Query(term): Query<Term>,
    cloud: Inject<Cloud>,
) -> Result<Json<MemberCandidates>> {
    let me = account.user.id;
    let id = resolve(&cloud, me, &reference).await?;
    guard_project(&cloud, &account, id, Ability::Administer).await?;
    let (people, groups) = cloud.projects.member_candidates(me, id, &term.q).await?;

    Ok(Json(MemberCandidates {
        people: people
            .into_iter()
            .map(|(id, username, display_name)| MentionPerson {
                id,
                username,
                display_name,
            })
            .collect(),
        groups: groups
            .into_iter()
            .map(|(id, name)| MemberGroup { id, name })
            .collect(),
    }))
}
