use acloud_api::{MailListView, MailSenderView, MailSettingsView, MailThreadView, MailboxView};
use acloud_core::mail::{Mailbox, Order, Query as MailQuery, Role};
use acloud_core::{Cloud, Error};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;

use crate::http::Result;
use crate::http::handlers::mail_rules::{rule_view, vacation_view};
use crate::support::Account;
use crate::support::mail_views::{self, Loaded};

pub const PAGE_SIZE: i64 = 50;
const THREAD_MESSAGES: i64 = 60;

#[laravel::query]
pub struct Listing {
    #[default]
    pub q: String,
    #[default]
    pub offset: u32,
    pub thread: Option<i64>,
    pub label: Option<String>,
}

fn order_of(role: Option<&str>) -> u8 {
    match role.and_then(Role::parse) {
        Some(Role::Inbox) => 0,
        Some(Role::Drafts) => 1,
        Some(Role::Sent) => 2,
        Some(Role::Archive) => 3,
        Some(Role::Junk) => 4,
        Some(Role::Trash) => 5,
        None => 6,
    }
}

async fn sidebar(cloud: &Cloud, user_id: i64) -> Result<(Vec<Mailbox>, Vec<MailboxView>)> {
    let mut boxes = cloud.mail.mailboxes(user_id).await?;
    boxes.sort_by(|a, b| {
        order_of(a.role.as_deref())
            .cmp(&order_of(b.role.as_deref()))
            .then_with(|| a.name.cmp(&b.name))
    });
    let statuses = task::map(boxes.clone(), 6, async |mailbox| {
        let status = cloud.mail.mailbox_status(user_id, mailbox.id).await?;
        Ok::<_, Error>(mail_views::mailbox(&mailbox, &status))
    })
    .await?;
    Ok((boxes, statuses))
}

async fn senders(cloud: &Cloud, account: &Account) -> Result<Vec<MailSenderView>> {
    let mut owned = cloud.mail.addresses_of(account.user.id).await?;
    owned.retain(|address| !address.is_catch_all);
    owned.sort_by_key(|address| address.kind != "primary");
    Ok(owned
        .iter()
        .map(|address| MailSenderView {
            name: account.user.display_name.clone(),
            address: format!("{}@{}", address.local_part, address.domain),
        })
        .collect())
}

async fn list(
    cloud: &Cloud,
    user_id: i64,
    folder: Option<&Mailbox>,
    listing: &Listing,
) -> Result<MailListView> {
    let offset = i64::from(listing.offset);
    let term = (!listing.q.trim().is_empty()).then(|| listing.q.trim().to_owned());
    let query = MailQuery {
        text: term,
        keyword: listing.label.clone(),
        order: Order::DateDescending,
        limit: Some(PAGE_SIZE + 1),
        offset: Some(offset),
        ..MailQuery::default()
    };
    let flat = folder.is_none_or(|found| found.role() == Some(Role::Drafts));
    let mut rows: Vec<_> = if flat {
        cloud
            .mail
            .search(user_id, folder.map(|found| found.id), &query)
            .await?
            .iter()
            .filter(|message| !message.is_deleted)
            .map(mail_views::single_row)
            .collect()
    } else {
        let id = folder.map_or(0, |found| found.id);
        cloud
            .mail
            .thread_summaries(user_id, id, &query)
            .await?
            .iter()
            .map(mail_views::thread_row)
            .collect()
    };
    let has_more = i64::try_from(rows.len()).is_ok_and(|count| count > PAGE_SIZE);
    rows.truncate(usize::try_from(PAGE_SIZE).unwrap_or_default());
    Ok(MailListView {
        folder: folder.map(|found| found.id),
        query: listing.q.clone(),
        label: listing.label.clone(),
        rows,
        offset,
        has_more,
    })
}

async fn thread(
    cloud: &Cloud,
    user_id: i64,
    boxes: &[Mailbox],
    folder: Option<&Mailbox>,
    id: i64,
) -> Result<Option<MailThreadView>> {
    let in_bin = folder.is_some_and(|found| matches!(found.role(), Some(Role::Trash | Role::Junk)));
    let query = MailQuery {
        thread_id: Some(id),
        limit: Some(THREAD_MESSAGES),
        ..MailQuery::default()
    };
    let mut found = cloud.mail.search(user_id, None, &query).await?;
    found.retain(|message| {
        let role = boxes
            .iter()
            .find(|mailbox| mailbox.id == message.mailbox_id)
            .and_then(Mailbox::role);
        !message.is_deleted && (in_bin || !matches!(role, Some(Role::Trash | Role::Junk)))
    });
    found.sort_by_key(|message| (message.sent_at, message.uid));
    let messages = task::map(found, 6, async |stored| -> Result<_> {
        let raw = cloud.mail.raw(&stored.blob).await?;
        let loaded = Loaded { stored, raw };
        let parsed = mail_views::parsed(&loaded)?;
        Ok(mail_views::message(&loaded.stored, &parsed))
    })
    .await?;
    let subject = messages.last().map(|last| last.subject.clone());
    Ok(subject.map(|subject| MailThreadView {
        thread_id: id,
        subject,
        messages,
    }))
}

async fn render(
    account: &Account,
    cloud: &Cloud,
    folder: Option<i64>,
    listing: &Listing,
) -> Result<Page> {
    let me = account.user.id;
    let (boxes, mailboxes) = sidebar(cloud, me).await?;
    let current = match folder {
        Some(id) => Some(
            boxes
                .iter()
                .find(|found| found.id == id)
                .ok_or(Error::NotFound)?,
        ),
        None => None,
    };
    let (list, thread) = tokio::try_join!(list(cloud, me, current, listing), async {
        match listing.thread {
            Some(id) => thread(cloud, me, &boxes, current, id).await,
            None => Ok(None),
        }
    })?;
    let senders_cloud = cloud.clone();
    let senders_account = account.clone();
    let senders = inertia::lazy(async move || -> laravel::Result<Vec<MailSenderView>> {
        Ok(senders(&senders_cloud, &senders_account).await?)
    });
    let labels_cloud = cloud.clone();
    let labels = inertia::lazy(async move || -> laravel::Result<Vec<String>> {
        Ok(labels_cloud.mail.labels(me).await?)
    });
    let rules_cloud = cloud.clone();
    let rules = inertia::lazy(
        async move || -> laravel::Result<Vec<acloud_api::MailRuleView>> {
            Ok(rules_cloud
                .mail
                .rules(me)
                .await?
                .iter()
                .map(rule_view)
                .collect())
        },
    );
    let vacation_cloud = cloud.clone();
    let vacation = inertia::lazy(
        async move || -> laravel::Result<acloud_api::MailVacationView> {
            Ok(vacation_view(&vacation_cloud.mail.vacation(me).await?))
        },
    );
    let settings_cloud = cloud.clone();
    let settings = inertia::lazy(async move || -> laravel::Result<MailSettingsView> {
        Ok(MailSettingsView {
            signature: settings_cloud.mail.signature(me).await?,
        })
    });

    Ok(inertia::render(
        "mail/Mail",
        props! { mailboxes, list, thread, senders => senders, settings => settings, rules => rules, vacation => vacation, labels => labels },
    ))
}

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    Query(listing): Query<Listing>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let inbox = cloud
        .mail
        .mailbox_by_role(account.user.id, Role::Inbox)
        .await?;

    render(&account, &cloud, Some(inbox.id), &listing).await
}

pub async fn folder(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    Query(listing): Query<Listing>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    render(&account, &cloud, Some(id), &listing).await
}

pub async fn search(
    Authenticated(account): Authenticated<Account>,
    Query(listing): Query<Listing>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    render(&account, &cloud, None, &listing).await
}
