mod access;
mod attachments;
mod comments;
mod content;
mod copy;
mod export;
mod model;
mod pages;
mod restrictions;
mod search;
mod social;
mod spaces;
mod spaces_read;
mod starter_pages;
mod templates;
mod templates_data;
mod text;
mod tree;
mod versions;

use std::sync::Arc;

use sqlx::PgPool;

use crate::blobs::Blobs;
use crate::notifications::{NewNotification, Notifications};

pub use attachments::{MAX_ATTACHMENT_BYTES, is_inline_image};
pub use export::{ExportPage, MAX_EXPORT_PAGES};
pub use model::{
    Attachment, Comment, DraftState, GrantView, Grantee, Hit, HitFilter, NewComment, PageNode,
    PageView, PersonRef, Reaction, RecentPage, Restriction, RestrictionSet, Role, Space,
    SpaceFields, SpaceStarter, Template, TemplateInfo, TrashEntry, VersionInfo, VersionView,
};
pub use text::{Extract, blank_document, extract, repair_document};

use crate::iam::Iam;

#[derive(Clone)]
pub struct Wiki {
    pub(crate) db: PgPool,
    pub(crate) notifications: Notifications,
    pub(crate) iam: Iam,
    pub(crate) blobs: Arc<Blobs>,
}

impl Wiki {
    pub(crate) async fn tell(
        &self,
        user: i64,
        kind: &str,
        by: &str,
        title: &str,
        page: i64,
    ) -> crate::Result<()> {
        let href = format!("/wiki/pages/{page}");
        self.notifications
            .push(
                user,
                NewNotification {
                    app: "wiki",
                    kind,
                    title: &format!("{by}: {title}"),
                    details: std::collections::BTreeMap::from([
                        ("by".to_owned(), by.to_owned()),
                        ("title".to_owned(), title.to_owned()),
                    ]),
                    href: Some(&href),
                },
            )
            .await?;
        Ok(())
    }

    pub(crate) const fn new(
        db: PgPool,
        notifications: Notifications,
        iam: Iam,
        blobs: Arc<Blobs>,
    ) -> Self {
        Self {
            db,
            notifications,
            iam,
            blobs,
        }
    }
}
