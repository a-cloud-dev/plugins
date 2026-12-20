use serde_json::Value;

use super::Wiki;
use super::model::{Role, Template, TemplateInfo};
use super::templates_data::{BUILTINS, document};
use crate::secret::unix_now;
use crate::{Error, Result};

impl Wiki {
    pub async fn templates(
        &self,
        user: i64,
        space: i64,
        locale: &str,
    ) -> Result<Vec<TemplateInfo>> {
        self.require_space(space, user, Role::View).await?;
        let de = locale.starts_with("de");
        let mut out: Vec<TemplateInfo> = BUILTINS
            .iter()
            .map(|b| TemplateInfo {
                id: format!("builtin:{}", b.id),
                title: (if de { b.title.0 } else { b.title.1 }).to_owned(),
                emoji: b.emoji.to_owned(),
                description: (if de { b.description.0 } else { b.description.1 }).to_owned(),
                custom: false,
            })
            .collect();
        let custom: Vec<TemplateInfo> = sqlx::query_as(
            "SELECT 'custom:' || id AS id, title, emoji, description, TRUE AS custom
             FROM wiki_templates WHERE space_id = $1 ORDER BY lower(title)",
        )
        .bind(space)
        .fetch_all(&self.db)
        .await?;
        out.extend(custom);
        Ok(out)
    }

    pub(super) async fn template(
        &self,
        user: i64,
        space: i64,
        id: &str,
        locale: &str,
    ) -> Result<Template> {
        let de = locale.starts_with("de");
        if let Some(name) = id.strip_prefix("builtin:") {
            let built = BUILTINS
                .iter()
                .find(|b| b.id == name)
                .ok_or(Error::NotFound)?;
            return Ok(Template {
                id: id.to_owned(),
                title: (if de { built.title.0 } else { built.title.1 }).to_owned(),
                emoji: built.emoji.to_owned(),
                description: String::new(),
                doc: document((built.build)(de)),
            });
        }
        let number: i64 = id
            .strip_prefix("custom:")
            .and_then(|n| n.parse().ok())
            .ok_or(Error::NotFound)?;
        let row: Option<(String, String, String, Value)> = sqlx::query_as(
            "SELECT title, emoji, description, doc FROM wiki_templates WHERE id = $1 AND space_id = $2",
        )
        .bind(number)
        .bind(space)
        .fetch_optional(&self.db)
        .await?;
        self.require_space(space, user, Role::View).await?;
        let (title, emoji, description, doc) = row.ok_or(Error::NotFound)?;
        Ok(Template {
            id: id.to_owned(),
            title,
            emoji,
            description,
            doc,
        })
    }

    pub async fn save_as_template(
        &self,
        user: i64,
        page: i64,
        title: &str,
        description: &str,
    ) -> Result<i64> {
        let found = self.require_page(page, user, Role::Edit).await?;
        let view = self.page(user, page).await?;
        let title = title.trim();
        if title.is_empty() || title.chars().count() > 120 {
            return Err(Error::invalid("title", "use 1 to 120 characters"));
        }
        Ok(sqlx::query_scalar(
            "INSERT INTO wiki_templates (space_id, owner_id, title, emoji, description, doc, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
        )
        .bind(found.space_id)
        .bind(user)
        .bind(title)
        .bind(&view.emoji)
        .bind(description.trim())
        .bind(&view.doc)
        .bind(unix_now())
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn update_template(
        &self,
        user: i64,
        space: i64,
        template: i64,
        title: &str,
        description: &str,
    ) -> Result<()> {
        self.require_space(space, user, Role::Edit).await?;
        let title = title.trim();
        if title.is_empty() || title.chars().count() > 120 {
            return Err(Error::invalid("title", "use 1 to 120 characters"));
        }
        let done = sqlx::query(
            "UPDATE wiki_templates SET title = $3, description = $4 WHERE id = $1 AND space_id = $2",
        )
        .bind(template)
        .bind(space)
        .bind(title)
        .bind(description.trim())
        .execute(&self.db)
        .await?;
        if done.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    pub async fn delete_template(&self, user: i64, space: i64, template: i64) -> Result<()> {
        self.require_space(space, user, Role::Edit).await?;
        sqlx::query("DELETE FROM wiki_templates WHERE id = $1 AND space_id = $2")
            .bind(template)
            .bind(space)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
