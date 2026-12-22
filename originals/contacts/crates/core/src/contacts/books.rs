use super::service::Contacts;
use crate::collections::{Collection, CollectionPatch, Kind, NewCollection, Role, Target};
use crate::secret::random_token;
use crate::{Error, Result};

const MAX_NAME: usize = 200;

#[derive(Clone, Debug)]
pub struct BookEntry {
    pub collection: Collection,
    pub home_uri: String,
    pub role: Role,
    pub owner_name: Option<String>,
    pub owner_display_name: Option<String>,
}

fn check_book(name: &str) -> Result<()> {
    if name.trim().is_empty() || name.chars().count() > MAX_NAME || name.contains(['\r', '\n']) {
        return Err(Error::invalid("name", "use 1 to 200 characters"));
    }
    Ok(())
}

impl Contacts {
    pub async fn books(&self, user: i64) -> Result<Vec<BookEntry>> {
        let mut entries: Vec<BookEntry> = self
            .collections
            .list(user, Kind::AddressBook)
            .await?
            .into_iter()
            .map(|collection| BookEntry {
                home_uri: collection.uri.clone(),
                collection,
                role: Role::Owner,
                owner_name: None,
                owner_display_name: None,
            })
            .collect();
        for shared in self
            .collections
            .shared_with(user, Kind::AddressBook)
            .await?
        {
            entries.push(BookEntry {
                collection: shared.collection,
                home_uri: shared.home_uri,
                role: shared.role,
                owner_name: Some(shared.owner_username),
                owner_display_name: Some(shared.owner_display_name),
            });
        }
        Ok(entries)
    }

    pub(super) async fn target(&self, user: i64, book: &str) -> Result<Target> {
        self.collections.target(user, Kind::AddressBook, book).await
    }

    pub async fn create_book(&self, user: i64, name: &str) -> Result<Collection> {
        check_book(name)?;
        let new = NewCollection {
            uri: random_token(12).to_lowercase(),
            display_name: name.to_owned(),
            description: String::new(),
            color: String::new(),
            timezone: String::new(),
            components: Vec::new(),
        };
        self.collections.create(user, Kind::AddressBook, new).await
    }

    pub async fn rename_book(&self, user: i64, uri: &str, name: &str) -> Result<Collection> {
        check_book(name)?;
        let access = self
            .collections
            .access(user, Kind::AddressBook, uri)
            .await?;
        if !access.grants.manage {
            return Err(Error::Forbidden);
        }
        let patch = CollectionPatch {
            display_name: Some(name.to_owned()),
            description: None,
            color: None,
            timezone: None,
        };
        self.collections
            .update(
                access.owner_id,
                Kind::AddressBook,
                &access.collection.uri,
                patch,
            )
            .await
    }

    pub async fn delete_book(&self, user: i64, uri: &str) -> Result<()> {
        if crate::collections::split_home_uri(uri).is_some() {
            return self.collections.leave(user, Kind::AddressBook, uri).await;
        }
        self.collections.delete(user, Kind::AddressBook, uri).await
    }
}
