use std::sync::Arc;

use acloud_api::{
    AddressBookView, BookDuplicates, ContactCounts, ContactList, ContactView, DuplicateGroup,
};
use acloud_core::{Cloud, Error as CoreError};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::Result;
use crate::support::calendar_views::convert;
use crate::support::{Account, contact_views};

const PAGE_SIZE: usize = 100;

#[laravel::query]
pub struct View {
    book: Option<String>,
    label: Option<String>,
    q: Option<String>,
    #[default]
    offset: u32,
    limit: Option<u32>,
    uid: Option<String>,
    mode: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    List,
    Card,
    Merge,
    Blank,
}

impl View {
    fn screen(&self) -> Screen {
        match (self.mode.as_deref(), &self.book, &self.uid) {
            (Some("merge"), ..) => Screen::Merge,
            (Some("new" | "import"), ..) => Screen::Blank,
            (None | Some("edit"), Some(_), Some(_)) => Screen::Card,
            _ => Screen::List,
        }
    }
}

fn missing(error: CoreError) -> Result<()> {
    match error {
        CoreError::NotFound | CoreError::Forbidden => Ok(()),
        other => Err(other.into()),
    }
}

async fn counts(cloud: &Cloud, me: i64) -> Result<ContactCounts> {
    let everything = cloud.contacts.list(me, None, None, None, 0, 1).await?;

    Ok(ContactCounts {
        total: everything.total,
        labels: convert(&everything.labels)?,
    })
}

async fn list(cloud: &Cloud, me: i64, view: &View) -> Result<Option<ContactList>> {
    if view.screen() != Screen::List {
        return Ok(None);
    }
    let limit = view.limit.map_or(PAGE_SIZE, |value| {
        usize::try_from(value).unwrap_or(PAGE_SIZE)
    });
    let found = cloud
        .contacts
        .list(
            me,
            view.book.as_deref(),
            view.q.as_deref(),
            view.label.as_deref(),
            usize::try_from(view.offset).unwrap_or(0),
            limit,
        )
        .await?;

    Ok(Some(contact_views::list(&found)?))
}

async fn contact(cloud: &Cloud, me: i64, view: &View) -> Result<Option<ContactView>> {
    let (Screen::Card, Some(book), Some(uid)) = (view.screen(), &view.book, &view.uid) else {
        return Ok(None);
    };
    match cloud.contacts.contact(me, book, uid).await {
        Ok(found) => Ok(Some(convert(&found)?)),
        Err(error) => missing(error).map(|()| None),
    }
}

async fn members(
    cloud: &Cloud,
    me: i64,
    book: &str,
    group: &DuplicateGroup,
) -> Result<Vec<ContactView>> {
    let mut found = Vec::new();
    for id in &group.ids {
        let uid = id.split_once('/').map_or(id.as_str(), |(_, uid)| uid);
        match cloud.contacts.contact(me, book, uid).await {
            Ok(view) => found.push(convert(&view)?),
            Err(error) => missing(error)?,
        }
    }

    Ok(found)
}

async fn duplicates(cloud: &Cloud, me: i64, view: &View) -> Result<Vec<BookDuplicates>> {
    if view.screen() != Screen::Merge {
        return Ok(Vec::new());
    }
    let books: Vec<String> = match &view.book {
        Some(book) => vec![book.clone()],
        None => cloud
            .contacts
            .books(me)
            .await?
            .into_iter()
            .filter(|entry| entry.role.can_write())
            .map(|entry| entry.home_uri)
            .collect(),
    };
    let mut found = Vec::new();
    for book in books {
        let groups: Vec<DuplicateGroup> = match cloud.contacts.duplicates(me, &book).await {
            Ok(groups) => convert(&groups)?,
            Err(error) => {
                missing(error)?;
                Vec::new()
            }
        };
        for group in groups {
            let members = members(cloud, me, &book, &group).await?;
            found.push(BookDuplicates {
                book: book.clone(),
                group,
                members,
            });
        }
    }

    Ok(found)
}

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    Query(view): Query<View>,
) -> Result<Page> {
    let me = account.user.id;
    let cloud: Arc<Cloud> = laravel::resolve::<Cloud>().await?.into();
    let books: Vec<AddressBookView> = cloud
        .contacts
        .books(me)
        .await?
        .iter()
        .map(contact_views::book)
        .collect();
    let view = Arc::new(view);
    let counts = {
        let cloud = Arc::clone(&cloud);
        inertia::lazy(async move || counts(&cloud, me).await.map_err(laravel::Error::from))
    };
    let list = {
        let (cloud, view) = (Arc::clone(&cloud), Arc::clone(&view));
        inertia::lazy(async move || list(&cloud, me, &view).await.map_err(laravel::Error::from))
    };
    let contact = {
        let (cloud, view) = (Arc::clone(&cloud), Arc::clone(&view));
        inertia::lazy(async move || {
            contact(&cloud, me, &view)
                .await
                .map_err(laravel::Error::from)
        })
    };
    let duplicates = inertia::lazy(async move || {
        duplicates(&cloud, me, &view)
            .await
            .map_err(laravel::Error::from)
    });

    Ok(inertia::render(
        "contacts/Contacts",
        props! { books, counts => counts, list => list, contact => contact, duplicates => duplicates },
    ))
}
