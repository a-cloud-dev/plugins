use acloud_core::Cloud;
use acloud_core::wiki::{Role, SpaceFields, SpaceStarter};
use laravel::prelude::*;

use crate::http::handlers::wiki_input::{GrantInput, HomeInput, SpaceInput, ToggleInput};
use crate::http::{Failure, Result};
use crate::support::{Account, wiki_views as views};

fn fields(input: &SpaceInput) -> Result<SpaceFields> {
    Ok(SpaceFields {
        key: input.key.clone(),
        name: input.name.clone(),
        description: input.description.clone().unwrap_or_default(),
        emoji: input.emoji.clone().unwrap_or_default(),
        color: input.color.clone().unwrap_or_default(),
        default_role: input.default_role.as_deref().map(Role::parse).transpose()?,
    })
}

fn starter(choice: Option<&str>) -> SpaceStarter {
    match choice {
        Some("team") => SpaceStarter::Team,
        Some("knowledge") => SpaceStarter::Knowledge,
        Some("project") => SpaceStarter::Project,
        _ => SpaceStarter::Blank,
    }
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<SpaceInput>,
) -> Result<Redirect> {
    let created = cloud
        .wiki
        .create_space(
            account.user.id,
            &fields(&input)?,
            starter(input.starter.as_deref()),
            &views::locale(input.locale.as_deref()),
        )
        .await
        .map_err(|error| Failure::on_field(error, "key"))?;

    Ok(Redirect::to(format!("/wiki/spaces/{}", created.key)))
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<SpaceInput>,
) -> Result<Redirect> {
    cloud
        .wiki
        .update_space(account.user.id, id, &fields(&input)?)
        .await?;

    Ok(Redirect::back())
}

pub async fn archive(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<ToggleInput>,
) -> Result<Redirect> {
    cloud
        .wiki
        .archive_space(account.user.id, id, input.on)
        .await?;

    Ok(Redirect::back())
}

pub async fn star(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<ToggleInput>,
) -> Result<Redirect> {
    cloud.wiki.star_space(account.user.id, id, input.on).await?;

    Ok(Redirect::back())
}

pub async fn watch(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<ToggleInput>,
) -> Result<Redirect> {
    cloud
        .wiki
        .watch_space(account.user.id, id, input.on)
        .await?;

    Ok(Redirect::back())
}

pub async fn grant(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<GrantInput>,
) -> Result<Redirect> {
    let grantee = views::grantee(input.user_id, input.group_id)?;
    cloud
        .wiki
        .set_space_grant(
            account.user.id,
            id,
            &grantee,
            input.role.as_deref().map(Role::parse).transpose()?,
        )
        .await?;

    Ok(Redirect::back())
}

pub async fn home(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<HomeInput>,
) -> Result<Redirect> {
    cloud
        .wiki
        .set_space_home(account.user.id, id, input.page_id)
        .await?;

    Ok(Redirect::back())
}
