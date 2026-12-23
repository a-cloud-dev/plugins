use crate::orders::{Payload, needed};
use pdfcraft_engine::{Changes, Edit, Hidden, Printing, Protection};
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Print {
    None,
    Low,
    High,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Allow {
    None,
    Pages,
    Fill,
    Comment,
    Most,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Trace {
    Metadata,
    Attachments,
    Comments,
    Fields,
    HiddenText,
    HiddenLayers,
    Bookmarks,
    Actions,
    Private,
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum FileOrder {
    About {
        key: String,
        value: String,
    },
    AddBookmark {
        #[serde(default)]
        parent: Vec<usize>,
        index: usize,
        title: String,
        page: usize,
    },
    NameBookmark {
        path: Vec<usize>,
        title: String,
    },
    AimBookmark {
        path: Vec<usize>,
        page: usize,
    },
    MoveBookmark {
        from: Vec<usize>,
        parent: Vec<usize>,
        index: usize,
    },
    RemoveBookmark {
        path: Vec<usize>,
    },
    BookmarksFromHeadings,
    Attach {
        name: String,
        about: Option<String>,
    },
    Detach {
        key: String,
    },
    Protect {
        open: Option<String>,
        change: Option<String>,
        print: Print,
        allow: Allow,
        copy: bool,
    },
    Unprotect,
    Clean {
        which: Vec<Trace>,
    },
    CleanAll,
    TakeIn {
        name: String,
    },
}

impl FileOrder {
    pub fn edit(self, payload: Payload) -> Result<Edit, String> {
        Ok(match self {
            Self::About { key, value } => Edit::SetInfo { key, value },
            Self::AddBookmark {
                parent,
                index,
                title,
                page,
            } => Edit::AddBookmark {
                parent,
                index,
                title,
                page,
                left: None,
                top: None,
            },
            Self::NameBookmark { path, title } => Edit::RenameBookmark { path, title },
            Self::AimBookmark { path, page } => Edit::SetBookmarkPage { path, page },
            Self::MoveBookmark {
                from,
                parent,
                index,
            } => Edit::MoveBookmark {
                from,
                to_parent: parent,
                index,
            },
            Self::RemoveBookmark { path } => Edit::DeleteBookmark { path },
            Self::BookmarksFromHeadings => Edit::BookmarksFromStructure,
            Self::Attach { name, about } => Edit::AddAttachment {
                name,
                bytes: needed(payload)?.to_vec(),
                description: about,
                mime: None,
            },
            Self::Detach { key } => Edit::DeleteAttachment { key },
            Self::Protect {
                open,
                change,
                print,
                allow,
                copy,
            } => Edit::Protect(Protection {
                open_password: open,
                permissions_password: change,
                printing: print.into(),
                changes: allow.into(),
                copy,
                ..Protection::default()
            }),
            Self::Unprotect => Edit::RemoveProtection,
            Self::Clean { which } => Edit::RemoveHidden {
                which: which.into_iter().map(Into::into).collect(),
            },
            Self::CleanAll => Edit::Sanitize,
            Self::TakeIn { name } => Edit::ImportData {
                name,
                bytes: needed(payload)?,
            },
        })
    }
}

impl From<Print> for Printing {
    fn from(print: Print) -> Self {
        match print {
            Print::None => Self::None,
            Print::Low => Self::Low,
            Print::High => Self::High,
        }
    }
}

impl From<Allow> for Changes {
    fn from(allow: Allow) -> Self {
        match allow {
            Allow::None => Self::None,
            Allow::Pages => Self::Pages,
            Allow::Fill => Self::FillSign,
            Allow::Comment => Self::CommentFillSign,
            Allow::Most => Self::AnyExceptExtract,
        }
    }
}

impl From<Trace> for Hidden {
    fn from(trace: Trace) -> Self {
        match trace {
            Trace::Metadata => Self::Metadata,
            Trace::Attachments => Self::Attachments,
            Trace::Comments => Self::Comments,
            Trace::Fields => Self::FormFields,
            Trace::HiddenText => Self::HiddenText,
            Trace::HiddenLayers => Self::HiddenLayers,
            Trace::Bookmarks => Self::Bookmarks,
            Trace::Actions => Self::LinksActionsScripts,
            Trace::Private => Self::PrivateData,
        }
    }
}
