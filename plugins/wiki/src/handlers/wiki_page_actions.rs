use acloud_core::Cloud;
use acloud_core::wiki::{Grantee, RestrictionSet};
use laravel::prelude::*;

use crate::http::handlers::wiki_input::{
    CopyInput, GranteeInput, LabelsInput, LookInput, MoveInput, NewPageInput, RestrictionsInput,
    StateInput, TemplateInput, ToggleInput,
};
use crate::http::{Failure, Result};
use crate::support::{Account, wiki_views as views};

pub async fn create(
    Authenticated(account): Authenticated<Account>,
    Params(space): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<NewPageInput>,
) -> Result<Redirect> {
    let page = cloud
        .wiki
        .create_page(
            account.user.id,
            space,
            input.parent_id,
            input.title.as_deref().unwrap_or_default(),
            input.template.as_deref(),
            &views::locale(input.locale.as_deref()),
        )
        .await?;

    Ok(Redirect::to(format!("/wiki/pages/{page}/edit")))
}

pub async fn discard(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<Redirect> {
    let me = account.user.id;
    let before = cloud.wiki.page(me, id).await?;
    cloud.wiki.discard_draft(me, id).await?;
    let target = if before.published {
        format!("/wiki/pages/{id}")
    } else {
        before.parent_id.map_or_else(
            || "/wiki".to_owned(),
            |parent| format!("/wiki/pages/{parent}"),
        )
    };

    Ok(Redirect::to(&target))
}

pub async fn look(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<LookInput>,
) -> Result<Redirect> {
    cloud
        .wiki
        .set_page_look(
            account.user.id,
            id,
            input.emoji.as_deref().unwrap_or_default(),
            input.cover.as_deref().unwrap_or_default(),
        )
        .await?;

    Ok(Redirect::back())
}

pub async fn relocate(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<MoveInput>,
) -> Result<Redirect> {
    cloud
        .wiki
        .move_page(
            account.user.id,
            id,
            input.space_id,
            input.parent_id,
            input.before_id,
        )
        .await?;

    Ok(Redirect::back())
}

pub async fn copy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<CopyInput>,
) -> Result<Redirect> {
    let created = cloud
        .wiki
        .copy_page(
            account.user.id,
            id,
            input.space_id,
            input.parent_id,
            input.with_children,
            &views::locale(input.locale.as_deref()),
        )
        .await?;

    Ok(Redirect::to(format!("/wiki/pages/{created}")))
}

pub async fn state(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<StateInput>,
) -> Result<Redirect> {
    let me = account.user.id;
    let before = cloud.wiki.page(me, id).await?;
    cloud.wiki.set_state(me, id, &input.state).await?;
    let target = match (input.state.as_str(), before.parent_id) {
        ("current", _) => format!("/wiki/pages/{id}"),
        (_, Some(parent)) => format!("/wiki/pages/{parent}"),
        (_, None) => {
            let space = cloud.wiki.space(me, before.space_id).await?;
            format!("/wiki/spaces/{}", space.key)
        }
    };

    Ok(Redirect::to(&target))
}

pub async fn purge(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<Redirect> {
    cloud.wiki.purge_page(account.user.id, id).await?;

    Ok(Redirect::back())
}

pub async fn labels(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<LabelsInput>,
) -> Result<Redirect> {
    cloud
        .wiki
        .set_labels(account.user.id, id, &input.labels)
        .await?;

    Ok(Redirect::back())
}

pub async fn watch(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<ToggleInput>,
) -> Result<Redirect> {
    cloud.wiki.watch(account.user.id, id, input.on).await?;

    Ok(Redirect::back())
}

pub async fn star(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<ToggleInput>,
) -> Result<Redirect> {
    cloud.wiki.star_page(account.user.id, id, input.on).await?;

    Ok(Redirect::back())
}

pub async fn react(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<ToggleInput>,
) -> Result<Redirect> {
    let emoji = input.emoji.unwrap_or_default();
    cloud
        .wiki
        .react(account.user.id, id, &emoji, input.on)
        .await?;

    Ok(Redirect::back())
}

fn grantees(list: &[GranteeInput]) -> Result<Vec<Grantee>> {
    list.iter()
        .map(|g| views::grantee(g.user_id, g.group_id))
        .collect()
}

pub async fn restrict(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<RestrictionsInput>,
) -> Result<Redirect> {
    let set = RestrictionSet {
        view: grantees(&input.view)?,
        edit: grantees(&input.edit)?,
    };
    cloud
        .wiki
        .set_restrictions(account.user.id, id, &set)
        .await?;

    Ok(Redirect::back())
}

pub async fn restore_version(
    Authenticated(account): Authenticated<Account>,
    Params((id, number)): Params<(i64, i32)>,
    cloud: Inject<Cloud>,
) -> Result<Redirect> {
    cloud
        .wiki
        .restore_version(account.user.id, id, number)
        .await?;

    Ok(Redirect::to(format!("/wiki/pages/{id}")))
}

pub async fn save_template(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<TemplateInput>,
) -> Result<Redirect> {
    cloud
        .wiki
        .save_as_template(
            account.user.id,
            id,
            &input.title,
            input.description.as_deref().unwrap_or_default(),
        )
        .await
        .map_err(|error| Failure::on_field(error, "title"))?;

    Ok(Redirect::back())
}

pub async fn update_template(
    Authenticated(account): Authenticated<Account>,
    Params((space, template)): Params<(i64, i64)>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<TemplateInput>,
) -> Result<Redirect> {
    cloud
        .wiki
        .update_template(
            account.user.id,
            space,
            template,
            &input.title,
            input.description.as_deref().unwrap_or_default(),
        )
        .await
        .map_err(|error| Failure::on_field(error, "title"))?;

    Ok(Redirect::back())
}

pub async fn delete_template(
    Authenticated(account): Authenticated<Account>,
    Params((space, template)): Params<(i64, i64)>,
    cloud: Inject<Cloud>,
) -> Result<Redirect> {
    cloud
        .wiki
        .delete_template(account.user.id, space, template)
        .await?;

    Ok(Redirect::back())
}
