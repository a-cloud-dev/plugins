use super::Wiki;
use super::model::{GrantView, Grantee, Role, Space, SpaceFields, SpaceStarter};
use super::starter_pages::starter_pages;
use crate::secret::unix_now;
use crate::{Error, Result};

pub(super) const SPACE_COLUMNS: &str = "s.id, s.key, s.name, s.description, s.emoji, s.color, s.kind, s.owner_id, s.default_role, s.home_page_id, s.state, s.created_at, wiki_space_role(s.id, $1) AS role, EXISTS (SELECT 1 FROM wiki_stars x WHERE x.user_id = $1 AND x.space_id = s.id) AS starred, EXISTS (SELECT 1 FROM wiki_space_watchers w WHERE w.user_id = $1 AND w.space_id = s.id) AS watching";

fn clean_key(raw: &str) -> Result<String> {
    let key = raw.trim().to_uppercase();
    let valid = !key.is_empty()
        && key.len() <= 32
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && !key.starts_with(['_', '-']);
    if valid {
        Ok(key)
    } else {
        Err(Error::invalid("key", "use letters, digits, - and _"))
    }
}

fn check_fields(fields: &SpaceFields) -> Result<()> {
    let name = fields.name.trim();
    if name.is_empty() || name.chars().count() > 120 {
        return Err(Error::invalid("name", "use 1 to 120 characters"));
    }
    if fields.description.chars().count() > 2000 {
        return Err(Error::invalid("description", "use at most 2000 characters"));
    }
    if !(fields.color.is_empty()
        || fields.color.len() == 7
            && fields.color.starts_with('#')
            && fields.color[1..].chars().all(|c| c.is_ascii_hexdigit()))
    {
        return Err(Error::invalid("color", "use #RRGGBB"));
    }
    if fields.default_role == Some(Role::Admin) {
        return Err(Error::invalid("defaultRole", "everyone cannot be an admin"));
    }
    Ok(())
}

impl Wiki {
    pub async fn create_space(
        &self,
        user: i64,
        fields: &SpaceFields,
        starter: SpaceStarter,
        locale: &str,
    ) -> Result<Space> {
        check_fields(fields)?;
        let key = clean_key(&fields.key)?;
        let color = if fields.color.is_empty() {
            "#1a73e8"
        } else {
            &fields.color
        };
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO wiki_spaces (key, name, description, emoji, color, owner_id, default_role, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
        )
        .bind(&key)
        .bind(fields.name.trim())
        .bind(fields.description.trim())
        .bind(&fields.emoji)
        .bind(color)
        .bind(user)
        .bind(fields.default_role.map(|role| role.rank() as i16))
        .bind(unix_now())
        .fetch_one(&self.db)
        .await
        .map_err(|error| Error::from(error).or_exists(&key))?;
        self.seed_space(user, id, starter, locale).await?;
        self.space(user, id).await
    }

    pub async fn personal_space(&self, user: i64, locale: &str) -> Result<Space> {
        let existing: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM wiki_spaces WHERE kind = 'personal' AND owner_id = $1",
        )
        .bind(user)
        .fetch_optional(&self.db)
        .await?;
        if let Some(id) = existing {
            return self.space(user, id).await;
        }
        let name: String = sqlx::query_scalar("SELECT display_name FROM users WHERE id = $1")
            .bind(user)
            .fetch_one(&self.db)
            .await?;
        let id: Option<i64> = sqlx::query_scalar(
            "INSERT INTO wiki_spaces (key, name, kind, owner_id, color, emoji, created_at)
             VALUES ($1, $2, 'personal', $3, '#5f6368', '🏠', $4)
             ON CONFLICT DO NOTHING RETURNING id",
        )
        .bind(format!("~{user}"))
        .bind(name)
        .bind(user)
        .bind(unix_now())
        .fetch_optional(&self.db)
        .await?;
        match id {
            Some(id) => {
                self.seed_space(user, id, SpaceStarter::Blank, locale)
                    .await?;
                self.space(user, id).await
            }
            None => {
                let id: i64 = sqlx::query_scalar(
                    "SELECT id FROM wiki_spaces WHERE kind = 'personal' AND owner_id = $1",
                )
                .bind(user)
                .fetch_one(&self.db)
                .await?;
                self.space(user, id).await
            }
        }
    }

    async fn seed_space(
        &self,
        user: i64,
        space: i64,
        starter: SpaceStarter,
        locale: &str,
    ) -> Result<()> {
        let mut home: Option<i64> = None;
        for entry in starter_pages(starter, locale) {
            let parent = if entry.child { home } else { None };
            let page = self
                .insert_published(user, space, parent, &entry.title, &entry.emoji, &entry.doc)
                .await?;
            if home.is_none() {
                home = Some(page);
                sqlx::query("UPDATE wiki_spaces SET home_page_id = $2 WHERE id = $1")
                    .bind(space)
                    .bind(page)
                    .execute(&self.db)
                    .await?;
            }
        }
        Ok(())
    }

    pub async fn update_space(&self, user: i64, id: i64, fields: &SpaceFields) -> Result<Space> {
        self.require_space(id, user, Role::Admin).await?;
        check_fields(fields)?;
        sqlx::query(
            "UPDATE wiki_spaces SET name = $2, description = $3, emoji = $4, color = $5,
             default_role = CASE WHEN kind = 'personal' THEN NULL ELSE $6 END WHERE id = $1",
        )
        .bind(id)
        .bind(fields.name.trim())
        .bind(fields.description.trim())
        .bind(&fields.emoji)
        .bind(if fields.color.is_empty() {
            "#1a73e8"
        } else {
            &fields.color
        })
        .bind(fields.default_role.map(|role| role.rank() as i16))
        .execute(&self.db)
        .await?;
        self.space(user, id).await
    }

    pub async fn set_space_home(&self, user: i64, space: i64, page: i64) -> Result<()> {
        self.require_space(space, user, Role::Admin).await?;
        let found: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM wiki_pages WHERE id = $1 AND space_id = $2 AND state = 'current'",
        )
        .bind(page)
        .bind(space)
        .fetch_optional(&self.db)
        .await?;
        found.ok_or(Error::NotFound)?;
        sqlx::query("UPDATE wiki_spaces SET home_page_id = $2 WHERE id = $1")
            .bind(space)
            .bind(page)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn archive_space(&self, user: i64, id: i64, archived: bool) -> Result<Space> {
        self.require_space(id, user, Role::Admin).await?;
        sqlx::query(
            "UPDATE wiki_spaces SET state = $2, archived_at = CASE WHEN $2 = 'archived' THEN $3 END WHERE id = $1",
        )
        .bind(id)
        .bind(if archived { "archived" } else { "current" })
        .bind(unix_now())
        .execute(&self.db)
        .await?;
        self.space(user, id).await
    }

    pub async fn space_grants(&self, user: i64, space: i64) -> Result<Vec<GrantView>> {
        self.require_space(space, user, Role::Admin).await?;
        Ok(sqlx::query_as(
            "SELECT g.id, g.user_id, g.group_id, coalesce(u.display_name, gr.name) AS name, g.role
             FROM wiki_space_grants g
             LEFT JOIN users u ON u.id = g.user_id
             LEFT JOIN groups gr ON gr.id = g.group_id
             WHERE g.space_id = $1 ORDER BY g.role DESC, lower(coalesce(u.display_name, gr.name))",
        )
        .bind(space)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn set_space_grant(
        &self,
        user: i64,
        space: i64,
        grantee: &Grantee,
        role: Option<Role>,
    ) -> Result<()> {
        self.require_space(space, user, Role::Admin).await?;
        let (user_id, group_id) = match grantee {
            Grantee::User(id) => (Some(*id), None),
            Grantee::Group(id) => (None, Some(*id)),
        };
        let column = if user_id.is_some() {
            "user_id"
        } else {
            "group_id"
        };
        let target = user_id.or(group_id);
        sqlx::query(&format!(
            "DELETE FROM wiki_space_grants WHERE space_id = $1 AND {column} = $2"
        ))
        .bind(space)
        .bind(target)
        .execute(&self.db)
        .await?;
        if let Some(role) = role {
            sqlx::query(
                "INSERT INTO wiki_space_grants (space_id, user_id, group_id, role) VALUES ($1, $2, $3, $4)",
            )
            .bind(space)
            .bind(user_id)
            .bind(group_id)
            .bind(role.rank() as i16)
            .execute(&self.db)
            .await
            .map_err(|error| match Error::from(error) {
                Error::Database(sqlx::Error::Database(failure)) if failure.is_foreign_key_violation() => Error::NotFound,
                other => other,
            })?;
        }
        Ok(())
    }
}
