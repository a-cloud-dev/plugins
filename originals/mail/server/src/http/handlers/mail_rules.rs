use acloud_api::{MailRuleView, MailVacationView};
use acloud_core::Cloud;
use acloud_core::mail::{NewRule, Rule, Vacation};
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct RuleInput {
    #[validate(required)]
    #[validate(one_of("from", "to", "subject"))]
    field: String,
    #[validate(required, max_length(200))]
    contains: String,
    #[validate(required)]
    #[validate(one_of("move", "read", "star"))]
    action: String,
    target_id: Option<i64>,
    enabled: bool,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct VacationInput {
    enabled: bool,
    #[validate(max_length(200))]
    subject: Option<String>,
    #[validate(max_length(4000))]
    body: Option<String>,
    starts_at: Option<i64>,
    ends_at: Option<i64>,
}

pub fn rule_view(rule: &Rule) -> MailRuleView {
    MailRuleView {
        id: rule.id,
        field: rule.field.clone(),
        contains: rule.contains.clone(),
        action: rule.action.clone(),
        target_id: rule.target_id,
        enabled: rule.is_enabled,
    }
}

pub fn vacation_view(vacation: &Vacation) -> MailVacationView {
    MailVacationView {
        enabled: vacation.is_enabled,
        subject: vacation.subject.clone(),
        body: vacation.body.clone(),
        starts_at: vacation.starts_at,
        ends_at: vacation.ends_at,
    }
}

fn new_rule(input: RuleInput) -> NewRule {
    NewRule {
        field: input.field,
        contains: input.contains,
        action: input.action,
        target_id: input.target_id,
        is_enabled: input.enabled,
    }
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<RuleInput>,
) -> Result<Response> {
    let created = cloud
        .mail
        .add_rule(account.user.id, &new_rule(input))
        .await?;

    Ok((StatusCode::CREATED, Json(rule_view(&created))).into_response())
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<RuleInput>,
) -> Result<Json<MailRuleView>> {
    let changed = cloud
        .mail
        .update_rule(account.user.id, id, &new_rule(input))
        .await?;

    Ok(Json(rule_view(&changed)))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    cloud.mail.delete_rule(account.user.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn vacation(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<VacationInput>,
) -> Result<Json<MailVacationView>> {
    let me = account.user.id;
    let vacation = Vacation {
        is_enabled: input.enabled,
        subject: input.subject.unwrap_or_default(),
        body: input.body.unwrap_or_default(),
        starts_at: input.starts_at,
        ends_at: input.ends_at,
    };
    cloud.mail.set_vacation(me, &vacation).await?;

    Ok(Json(vacation_view(&cloud.mail.vacation(me).await?)))
}
