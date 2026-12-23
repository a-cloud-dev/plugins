use acloud::prelude::*;

use crate::category;
use crate::mailbox::{Folders, Kind, Narrow};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Place {
    Inbox,
    Starred,
    Snoozed,
    Sent,
    Drafts,
    Scheduled,
    All,
    Spam,
    Trash,
    Label(String),
    Folder(String),
    Category(String),
}

impl Place {
    pub fn read(name: &str) -> Self {
        match name.split_once(':') {
            Some(("label", keyword)) => return Self::Label(keyword.to_owned()),
            Some(("folder", id)) => return Self::Folder(id.to_owned()),
            Some(("category", name)) if category::ALL.contains(&name) => {
                return Self::Category(name.to_owned());
            }
            _ => {}
        }
        match name {
            "starred" => Self::Starred,
            "snoozed" => Self::Snoozed,
            "sent" => Self::Sent,
            "drafts" => Self::Drafts,
            "scheduled" => Self::Scheduled,
            "all" => Self::All,
            "spam" => Self::Spam,
            "trash" => Self::Trash,
            _ => Self::Inbox,
        }
    }

    pub fn name(&self) -> String {
        match self {
            Self::Inbox => "inbox".to_owned(),
            Self::Starred => "starred".to_owned(),
            Self::Snoozed => "snoozed".to_owned(),
            Self::Sent => "sent".to_owned(),
            Self::Drafts => "drafts".to_owned(),
            Self::Scheduled => "scheduled".to_owned(),
            Self::All => "all".to_owned(),
            Self::Spam => "spam".to_owned(),
            Self::Trash => "trash".to_owned(),
            Self::Label(keyword) => format!("label:{keyword}"),
            Self::Folder(id) => format!("folder:{id}"),
            Self::Category(name) => format!("category:{name}"),
        }
    }

    pub fn folder(&self, folders: &Folders) -> Result<Option<String>> {
        let kind = match self {
            Self::Inbox | Self::Category(_) => Kind::Inbox,
            Self::Sent => Kind::Sent,
            Self::Drafts => Kind::Drafts,
            Self::Spam => Kind::Spam,
            Self::Trash => Kind::Trash,
            Self::Folder(id) => {
                let found = folders.get(id).ok_or_else(Error::not_found)?;
                return Ok(Some(found.id.clone()));
            }
            _ => return Ok(None),
        };
        folders.of(kind).map(|id| Some(id.to_owned()))
    }

    pub fn narrow(&self, folders: &Folders) -> Result<Narrow> {
        Ok(Narrow {
            folder: self.folder(folders)?,
            starred: *self == Self::Starred,
            label: match self {
                Self::Label(keyword) => keyword.clone(),
                Self::Category(name) => category::keyword(name),
                _ => String::new(),
            },
            ..Narrow::default()
        })
    }
}
