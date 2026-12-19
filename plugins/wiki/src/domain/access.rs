use super::Wiki;
use super::model::Role;
use crate::iam::{Held, Resource};
use crate::{Error, Result};

#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PageRef {
    pub space_id: i64,
    pub parent_id: Option<i64>,
    pub state: String,
    pub role: i32,
    pub title: String,
}

impl PageRef {
    pub(crate) fn held(&self) -> Held {
        Held::wiki(self.role, self.space_id)
    }
}

impl Wiki {
    pub async fn space_role(&self, space: i64, user: i64) -> Result<i32> {
        Ok(sqlx::query_scalar("SELECT wiki_space_role($1, $2)")
            .bind(space)
            .bind(user)
            .fetch_one(&self.db)
            .await?)
    }

    pub async fn page_role(&self, page: i64, user: i64) -> Result<i32> {
        let role: Option<i32> = sqlx::query_scalar("SELECT wiki_page_role($1, $2)")
            .bind(page)
            .bind(user)
            .fetch_one(&self.db)
            .await?;
        Ok(role.unwrap_or(0))
    }

    pub(crate) async fn require_space(&self, space: i64, user: i64, need: Role) -> Result<i32> {
        let role = self.space_role(space, user).await?;
        self.iam
            .require_held(
                user,
                need.action(),
                Resource::space(space),
                &Held::wiki(role, space),
            )
            .await?;
        Ok(role)
    }

    pub(crate) async fn require_page(&self, page: i64, user: i64, need: Role) -> Result<PageRef> {
        let found: Option<PageRef> = sqlx::query_as(
            "SELECT space_id, parent_id, state, wiki_page_role(id, $2) AS role, title
             FROM wiki_pages WHERE id = $1",
        )
        .bind(page)
        .bind(user)
        .fetch_optional(&self.db)
        .await?;
        let found = found.ok_or(Error::NotFound)?;
        self.iam
            .require_held(user, need.action(), Resource::page(page), &found.held())
            .await?;
        Ok(found)
    }

    pub(crate) async fn require_editable(&self, page: i64, user: i64) -> Result<PageRef> {
        let found = self.require_page(page, user, Role::Edit).await?;
        if found.state != "current" {
            return Err(Error::invalid(
                "page",
                "the page is archived or in the trash",
            ));
        }
        let space_state: String = sqlx::query_scalar("SELECT state FROM wiki_spaces WHERE id = $1")
            .bind(found.space_id)
            .fetch_one(&self.db)
            .await?;
        if space_state != "current" {
            return Err(Error::invalid("space", "the space is archived"));
        }
        Ok(found)
    }
}
