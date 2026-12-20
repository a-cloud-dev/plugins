use serde_json::Value;

use super::Wiki;
use super::model::Role;
use super::pages::clean_title;
use crate::{Error, Result};

const MAX_COPIED_PAGES: usize = 500;

#[derive(Clone, Copy)]
struct Place {
    space: i64,
    parent: Option<i64>,
}

impl Wiki {
    pub async fn copy_page(
        &self,
        user: i64,
        page: i64,
        to_space: i64,
        to_parent: Option<i64>,
        with_children: bool,
        locale: &str,
    ) -> Result<i64> {
        let source = self.require_page(page, user, Role::View).await?;
        self.require_space(to_space, user, Role::Edit).await?;
        if let Some(parent) = to_parent {
            let target = self.require_editable(parent, user).await?;
            if target.space_id != to_space {
                return Err(Error::invalid("parent", "the parent is in another space"));
            }
        }
        let prefix = if locale.starts_with("de") {
            "Kopie von"
        } else {
            "Copy of"
        };
        let title = clean_title(&format!("{prefix} {}", source.title))?;
        let mut budget = MAX_COPIED_PAGES;
        let place = Place {
            space: to_space,
            parent: to_parent,
        };
        self.copy_one(user, page, place, Some(title), with_children, &mut budget)
            .await
    }

    async fn copy_one(
        &self,
        user: i64,
        page: i64,
        place: Place,
        title: Option<String>,
        with_children: bool,
        budget: &mut usize,
    ) -> Result<i64> {
        if *budget == 0 {
            return Err(Error::invalid("page", "too many pages to copy"));
        }
        *budget -= 1;
        let row: (String, String, String, Option<Value>) = sqlx::query_as(
            "SELECT p.title, p.emoji, p.cover, v.doc FROM wiki_pages p
             LEFT JOIN wiki_versions v ON v.id = p.published_version WHERE p.id = $1",
        )
        .bind(page)
        .fetch_one(&self.db)
        .await?;
        let doc = row.3.unwrap_or_else(super::text::blank_document);
        let title = title.unwrap_or(row.0);
        let created = self
            .insert_published(user, place.space, place.parent, &title, &row.1, &doc)
            .await?;
        sqlx::query("UPDATE wiki_pages SET cover = $2 WHERE id = $1")
            .bind(created)
            .bind(&row.2)
            .execute(&self.db)
            .await?;
        self.carry_attachments(page, created).await?;
        sqlx::query("INSERT INTO wiki_labels (page_id, label) SELECT $2, label FROM wiki_labels WHERE page_id = $1")
            .bind(page)
            .bind(created)
            .execute(&self.db)
            .await?;
        if with_children {
            let children: Vec<i64> = sqlx::query_scalar(
                "SELECT id FROM wiki_pages WHERE parent_id = $1 AND state = 'current'
                 AND published_version IS NOT NULL AND wiki_page_role(id, $2) > 0 ORDER BY position, id",
            )
            .bind(page)
            .bind(user)
            .fetch_all(&self.db)
            .await?;
            for child in children {
                Box::pin(self.copy_one(
                    user,
                    child,
                    Place {
                        space: place.space,
                        parent: Some(created),
                    },
                    None,
                    true,
                    budget,
                ))
                .await?;
            }
        }
        Ok(created)
    }

    async fn carry_attachments(&self, from: i64, to: i64) -> Result<()> {
        let pairs = self.copy_attachments(from, to).await?;
        if pairs.is_empty() {
            return Ok(());
        }
        let (doc, cover): (Option<Value>, String) = sqlx::query_as(
            "SELECT v.doc, p.cover FROM wiki_pages p LEFT JOIN wiki_versions v ON v.id = p.published_version WHERE p.id = $1",
        )
        .bind(to)
        .fetch_one(&self.db)
        .await?;
        let mut text = doc.map(|doc| doc.to_string());
        let mut cover = cover;
        for (old, new) in pairs {
            if let Some(text) = text.as_mut() {
                *text = text.replace(
                    &format!("/wiki/attachments/{old}\""),
                    &format!("/wiki/attachments/{new}\""),
                );
            }
            if cover == format!("attachment:{old}") {
                cover = format!("attachment:{new}");
            }
        }
        if let Some(text) = text {
            let doc: Value = serde_json::from_str(&text).map_err(|_| Error::WorkerStopped)?;
            sqlx::query("UPDATE wiki_versions SET doc = $2 WHERE id = (SELECT published_version FROM wiki_pages WHERE id = $1)")
                .bind(to)
                .bind(&doc)
                .execute(&self.db)
                .await?;
        }
        sqlx::query("UPDATE wiki_pages SET cover = $2 WHERE id = $1")
            .bind(to)
            .bind(&cover)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
