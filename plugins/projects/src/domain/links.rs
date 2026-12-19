use super::Projects;
use super::activity;
use super::model::Role;
use crate::files::Permissions;
use crate::secret::unix_now;
use crate::{Error, Result};

const KINDS: &[&str] = &["blocks", "relates", "duplicates", "clones"];

impl Projects {
    pub async fn add_link(&self, user: i64, from: i64, to_key: &str, kind: &str) -> Result<()> {
        self.issue_access(user, from, Role::Member).await?;
        if !KINDS.contains(&kind) {
            return Err(Error::invalid("kind", "unknown link kind"));
        }
        let to = self
            .issue_by_key(user, to_key)
            .await
            .map_err(|_| Error::invalid("issue", "unknown issue"))?;
        if to == from {
            return Err(Error::invalid("issue", "an issue cannot link to itself"));
        }
        let mut tx = self.db.begin().await?;
        sqlx::query("INSERT INTO issue_links (from_id, to_id, kind) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
            .bind(from)
            .bind(to)
            .bind(kind)
            .execute(&mut *tx)
            .await?;
        activity::log(
            &mut tx,
            from,
            user,
            "link",
            None,
            Some(&format!("{kind} {to_key}")),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn remove_link(&self, user: i64, link: i64) -> Result<()> {
        let from: i64 = sqlx::query_scalar("SELECT from_id FROM issue_links WHERE id = $1")
            .bind(link)
            .fetch_optional(&self.db)
            .await?
            .ok_or(Error::NotFound)?;
        self.issue_access(user, from, Role::Member).await?;
        sqlx::query("DELETE FROM issue_links WHERE id = $1")
            .bind(link)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn watch(&self, user: i64, issue: i64, watching: bool) -> Result<()> {
        self.issue_access(user, issue, Role::Viewer).await?;
        if watching {
            sqlx::query("INSERT INTO issue_watchers (issue_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        } else {
            sqlx::query("DELETE FROM issue_watchers WHERE issue_id = $1 AND user_id = $2")
        }
        .bind(issue)
        .bind(user)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn attach_file(&self, user: i64, issue: i64, node: i64) -> Result<()> {
        self.issue_access(user, issue, Role::Member).await?;
        let entry = self
            .files
            .find(user, node)
            .await
            .map_err(|_| Error::invalid("node", "unknown file"))?;
        if entry.node.is_dir {
            return Err(Error::invalid("node", "attach a file, not a folder"));
        }
        entry.permissions.require(Permissions::READ)?;
        let mut tx = self.db.begin().await?;
        sqlx::query(
            "INSERT INTO issue_attachments (issue_id, node_id, added_by, created_at) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING",
        )
        .bind(issue)
        .bind(node)
        .bind(user)
        .bind(unix_now())
        .execute(&mut *tx)
        .await?;
        activity::log(&mut tx, issue, user, "attachment", None, Some(&entry.name)).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn detach_file(&self, user: i64, attachment: i64) -> Result<()> {
        let issue: i64 = sqlx::query_scalar("SELECT issue_id FROM issue_attachments WHERE id = $1")
            .bind(attachment)
            .fetch_optional(&self.db)
            .await?
            .ok_or(Error::NotFound)?;
        self.issue_access(user, issue, Role::Member).await?;
        sqlx::query("DELETE FROM issue_attachments WHERE id = $1")
            .bind(attachment)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
