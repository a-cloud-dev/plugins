use super::Wiki;
use super::model::{Grantee, Restriction, RestrictionSet, Role};
use crate::Result;
use crate::iam::Resource;
use crate::iam::catalogue::WIKI_RESTRICT;

impl Wiki {
    pub async fn restrictions(&self, user: i64, page: i64) -> Result<Vec<Restriction>> {
        self.require_page(page, user, Role::Edit).await?;
        Ok(sqlx::query_as::<_, (String, Option<i64>, Option<i64>, String)>(
            "SELECT r.kind, r.user_id, r.group_id, coalesce(u.display_name, g.name)
             FROM wiki_restrictions r LEFT JOIN users u ON u.id = r.user_id LEFT JOIN groups g ON g.id = r.group_id
             WHERE r.page_id = $1 ORDER BY r.kind, 4",
        )
        .bind(page)
        .fetch_all(&self.db)
        .await?
        .into_iter()
        .map(|(kind, user_id, group_id, name)| Restriction { kind, user_id, group_id, name })
        .collect())
    }

    pub async fn set_restrictions(&self, user: i64, page: i64, set: &RestrictionSet) -> Result<()> {
        let found = self.require_editable(page, user).await?;
        self.iam
            .require_held(user, WIKI_RESTRICT, Resource::page(page), &found.held())
            .await?;
        let mut tx = self.db.begin().await?;
        sqlx::query("DELETE FROM wiki_restrictions WHERE page_id = $1")
            .bind(page)
            .execute(&mut *tx)
            .await?;
        for (kind, list) in [("view", &set.view), ("edit", &set.edit)] {
            if list.is_empty() {
                continue;
            }
            let mut all: Vec<&Grantee> = list.iter().collect();
            let me = Grantee::User(user);
            if !all.contains(&&me) {
                all.push(&me);
            }
            for grantee in all {
                let (user_id, group_id) = match grantee {
                    Grantee::User(id) => (Some(*id), None),
                    Grantee::Group(id) => (None, Some(*id)),
                };
                sqlx::query(
                    "INSERT INTO wiki_restrictions (page_id, kind, user_id, group_id) VALUES ($1, $2, $3, $4)
                     ON CONFLICT DO NOTHING",
                )
                .bind(page)
                .bind(kind)
                .bind(user_id)
                .bind(group_id)
                .execute(&mut *tx)
                .await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }
}
