use acloud_api::{IssueImportRequest, IssueImportResult};
use acloud_core::Cloud;
use axum::body::Bytes;
use axum::http::header;
use axum::response::Response;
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

pub async fn export(
    Authenticated(account): Authenticated<Account>,
    Query(term): Query<Term>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    let data = cloud.projects.export_csv(account.user.id, &term.q).await?;
    let response = Response::builder()
        .header(header::CONTENT_TYPE, "text/csv; charset=utf-8")
        .header(
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"issues.csv\"",
        )
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .body(data.into())
        .map_err(|error| laravel::Error::new(500, error))?;

    Ok(response)
}

pub async fn import(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<IssueImportResult>> {
    let input: IssueImportRequest = parse_body(&body)?;
    let me = account.user.id;
    let project = resolve(&cloud, me, &reference).await?;
    guard_project(&cloud, &account, project, Ability::Edit).await?;
    let done = cloud
        .projects
        .import_csv(me, project, input.csv.as_bytes())
        .await?;

    Ok(Json(convert(&done)?))
}
