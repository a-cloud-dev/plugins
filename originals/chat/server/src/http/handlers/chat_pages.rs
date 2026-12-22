use acloud_core::access::TargetKind;
use acloud_matrix::Matrix;
use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::config::{CallsConfig, ClusterConfig};
use crate::http::Result;
use crate::http::middleware::zone;
use crate::support::Account;
use crate::support::chat::{self, Open, fail};

#[laravel::query]
#[derive(Default)]
pub struct Opened {
    thread: Option<String>,
    window: Option<i64>,
    around: Option<String>,
    since: Option<i64>,
    q: Option<String>,
}

async fn render(
    account: &Account,
    matrix: &Matrix,
    calls: bool,
    cluster: &ClusterConfig,
    http_request: &Request,
    room: Option<&str>,
    opened: &Opened,
) -> Result<Page> {
    let session = matrix
        .web_session(account.user.id, "web")
        .await
        .map_err(|error| fail(&error))?;
    let (snapshot, trust) =
        zone::resolve_request_trust(http_request, &matrix.cloud, cluster).await?;
    let files_access = zone::resource_access_for(&snapshot, &trust, TargetKind::App, "files");
    let open = Open {
        matrix,
        user_id: account.user.id,
        viewer: &session.mxid,
        calls,
        thread: opened.thread.as_deref(),
        window: opened.window,
        around: opened.around.as_deref(),
        since: opened.since,
        query: opened.q.as_deref(),
        files_access,
    };
    let chat = chat::home(&open, room).await?;

    Ok(inertia::render("chat/Index", props! { chat }))
}

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    matrix: Inject<Matrix>,
    config: Section<CallsConfig>,
    cluster: Section<ClusterConfig>,
    http_request: Request,
) -> Result<Page> {
    render(
        &account,
        &matrix,
        config.enabled(),
        &cluster,
        &http_request,
        None,
        &Opened::default(),
    )
    .await
}

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    Params(room): Params<String>,
    Query(opened): Query<Opened>,
    matrix: Inject<Matrix>,
    config: Section<CallsConfig>,
    cluster: Section<ClusterConfig>,
    http_request: Request,
) -> Result<Page> {
    render(
        &account,
        &matrix,
        config.enabled(),
        &cluster,
        &http_request,
        Some(&room),
        &opened,
    )
    .await
}
