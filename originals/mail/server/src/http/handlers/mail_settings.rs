use acloud_api::{MailSettingsView, MailSuggestion};
use acloud_core::Cloud;
use acloud_core::mail::{Order, Query as MailQuery, Role};
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;

const LIMIT: usize = 8;
const CANDIDATES: i64 = 60;

#[laravel::input]
#[validate(authenticated)]
pub struct SettingsInput {
    #[validate(max_length(4000))]
    signature: Option<String>,
}

#[laravel::query]
pub struct Term {
    #[default]
    q: String,
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<SettingsInput>,
) -> Result<Json<MailSettingsView>> {
    let me = account.user.id;
    cloud
        .mail
        .set_signature(me, input.signature.as_deref().unwrap_or_default())
        .await?;

    Ok(Json(MailSettingsView {
        signature: cloud.mail.signature(me).await?,
    }))
}

fn split(list: &str) -> Vec<(String, String)> {
    list.split(", ")
        .filter_map(|part| {
            let (name, rest) = part.rsplit_once(" <").unwrap_or(("", part));
            let address = rest.trim_end_matches('>').trim();
            address.contains('@').then(|| {
                (
                    name.trim_matches('"').to_owned(),
                    address.to_ascii_lowercase(),
                )
            })
        })
        .collect()
}

fn matches(name: &str, address: &str, needle: &str) -> bool {
    name.to_lowercase().contains(needle) || address.contains(needle)
}

async fn from_contacts(cloud: &Cloud, user: i64, q: &str) -> Result<Vec<MailSuggestion>> {
    let found = cloud
        .contacts
        .list(user, None, Some(q), None, 0, LIMIT)
        .await?;

    Ok(found
        .contacts
        .iter()
        .filter_map(|contact| {
            contact.email.as_ref().map(|email| MailSuggestion {
                name: contact.full_name.clone(),
                address: email.to_ascii_lowercase(),
                source: "contact".to_owned(),
            })
        })
        .collect())
}

async fn from_history(cloud: &Cloud, user: i64, needle: &str) -> Result<Vec<MailSuggestion>> {
    let mut found = Vec::new();
    for (role, outgoing) in [(Role::Sent, true), (Role::Inbox, false)] {
        let mailbox = cloud.mail.mailbox_by_role(user, role).await?;
        let query = MailQuery {
            text: Some(needle.to_owned()),
            order: Order::DateDescending,
            limit: Some(CANDIDATES),
            ..MailQuery::default()
        };
        for message in cloud.mail.search(user, Some(mailbox.id), &query).await? {
            let list = if outgoing {
                &message.to_text
            } else {
                &message.from_text
            };
            for (name, address) in split(list) {
                if matches(&name, &address, needle) {
                    found.push(MailSuggestion {
                        name,
                        address,
                        source: "recent".to_owned(),
                    });
                }
            }
        }
    }
    Ok(found)
}

pub async fn suggestions(
    Authenticated(account): Authenticated<Account>,
    Query(term): Query<Term>,
    cloud: Inject<Cloud>,
) -> Result<Json<Vec<MailSuggestion>>> {
    let needle = term.q.trim().to_lowercase();
    if needle.chars().count() < 2 {
        return Ok(Json(Vec::new()));
    }
    let me = account.user.id;
    let mut all = from_contacts(&cloud, me, &needle).await?;
    all.extend(from_history(&cloud, me, &needle).await?);
    let mut seen: Vec<String> = Vec::new();
    all.retain(|entry| {
        let fresh = !seen.contains(&entry.address);
        seen.push(entry.address.clone());
        fresh
    });
    all.truncate(LIMIT);

    Ok(Json(all))
}
