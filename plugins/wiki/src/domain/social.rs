use super::Wiki;
use super::model::{RecentPage, Role};
use crate::secret::unix_now;
use crate::{Error, Result};

const REACTIONS: [&str; 6] = ["👍", "❤️", "🎉", "😄", "🤔", "👀"];
const MAX_LABELS: usize = 20;

const RECENT: &str = "p.id, p.space_id, s.key AS space_key, s.name AS space_name, p.title, p.emoji, $AT AS at, le.display_name AS editor
    FROM wiki_pages p JOIN wiki_spaces s ON s.id = p.space_id LEFT JOIN users le ON le.id = p.last_editor_id";

fn clean_label(raw: &str) -> Option<String> {
    let label: String = raw
        .trim()
        .trim_start_matches('#')
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
        .replace(',', "");
    (!label.is_empty() && label.chars().count() <= 40).then_some(label)
}

impl Wiki {
    pub async fn set_labels(&self, user: i64, page: i64, labels: &[String]) -> Result<Vec<String>> {
        self.require_editable(page, user).await?;
        let mut clean: Vec<String> = labels.iter().filter_map(|l| clean_label(l)).collect();
        clean.sort();
        clean.dedup();
        if clean.len() > MAX_LABELS {
            return Err(Error::invalid("labels", "use at most 20 labels"));
        }
        let mut tx = self.db.begin().await?;
        sqlx::query("DELETE FROM wiki_labels WHERE page_id = $1")
            .bind(page)
            .execute(&mut *tx)
            .await?;
        sqlx::query("INSERT INTO wiki_labels (page_id, label) SELECT $1, unnest($2::text[])")
            .bind(page)
            .bind(&clean)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(clean)
    }

    pub async fn space_labels(&self, user: i64, space: i64) -> Result<Vec<(String, i64)>> {
        self.require_space(space, user, Role::View).await?;
        Ok(sqlx::query_as(
            "SELECT l.label, count(*) FROM wiki_labels l JOIN wiki_pages p ON p.id = l.page_id
             WHERE p.space_id = $2 AND p.state = 'current' AND wiki_page_role(p.id, $1) > 0
             GROUP BY l.label ORDER BY count(*) DESC, l.label LIMIT 100",
        )
        .bind(user)
        .bind(space)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn watch(&self, user: i64, page: i64, on: bool) -> Result<()> {
        self.require_page(page, user, Role::View).await?;
        if on {
            sqlx::query("INSERT INTO wiki_watchers (page_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        } else {
            sqlx::query("DELETE FROM wiki_watchers WHERE page_id = $1 AND user_id = $2")
        }
        .bind(page)
        .bind(user)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn react(&self, user: i64, page: i64, emoji: &str, on: bool) -> Result<()> {
        self.require_page(page, user, Role::View).await?;
        if !REACTIONS.contains(&emoji) {
            return Err(Error::invalid("emoji", "not an available reaction"));
        }
        if on {
            sqlx::query("INSERT INTO wiki_reactions (page_id, user_id, emoji) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
        } else {
            sqlx::query("DELETE FROM wiki_reactions WHERE page_id = $1 AND user_id = $2 AND emoji = $3")
        }
        .bind(page)
        .bind(user)
        .bind(emoji)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn star_page(&self, user: i64, page: i64, on: bool) -> Result<()> {
        self.require_page(page, user, Role::View).await?;
        if on {
            sqlx::query("INSERT INTO wiki_stars (user_id, page_id, created_at) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
                .bind(user)
                .bind(page)
                .bind(unix_now())
        } else {
            sqlx::query("DELETE FROM wiki_stars WHERE user_id = $1 AND page_id = $2")
                .bind(user)
                .bind(page)
        }
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn record_visit(&self, user: i64, page: i64) -> Result<()> {
        self.require_page(page, user, Role::View).await?;
        sqlx::query(
            "INSERT INTO wiki_visits (page_id, user_id, visited_at) VALUES ($1, $2, $3)
             ON CONFLICT (page_id, user_id) DO UPDATE SET visited_at = $3, visits = wiki_visits.visits + 1",
        )
        .bind(page)
        .bind(user)
        .bind(unix_now())
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn recently_visited(&self, user: i64, limit: i64) -> Result<Vec<RecentPage>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {} JOIN wiki_visits v ON v.page_id = p.id AND v.user_id = $1
             WHERE p.state = 'current' AND wiki_page_role(p.id, $1) > 0
             ORDER BY v.visited_at DESC LIMIT $2",
            RECENT.replace("$AT", "v.visited_at")
        ))
        .bind(user)
        .bind(limit.clamp(1, 50))
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn recently_updated(&self, user: i64, limit: i64) -> Result<Vec<RecentPage>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {}
             WHERE p.state = 'current' AND p.published_version IS NOT NULL AND s.state = 'current'
               AND wiki_page_role(p.id, $1) > 0
             ORDER BY p.last_edited_at DESC NULLS LAST LIMIT $2",
            RECENT.replace("$AT", "coalesce(p.last_edited_at, p.created_at)")
        ))
        .bind(user)
        .bind(limit.clamp(1, 50))
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn starred_pages(&self, user: i64) -> Result<Vec<RecentPage>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {} JOIN wiki_stars x ON x.page_id = p.id AND x.user_id = $1
             WHERE p.state = 'current' AND wiki_page_role(p.id, $1) > 0
             ORDER BY x.created_at DESC",
            RECENT.replace("$AT", "x.created_at")
        ))
        .bind(user)
        .fetch_all(&self.db)
        .await?)
    }

    pub(super) async fn announce(
        &self,
        author: i64,
        page: i64,
        title: &str,
        number: i32,
        mentioned: &[i64],
    ) -> Result<()> {
        let name: String = sqlx::query_scalar("SELECT display_name FROM users WHERE id = $1")
            .bind(author)
            .fetch_one(&self.db)
            .await?;
        let watchers: Vec<i64> = if number > 1 {
            sqlx::query_scalar("SELECT user_id FROM wiki_watchers WHERE page_id = $1")
                .bind(page)
                .fetch_all(&self.db)
                .await?
        } else {
            Vec::new()
        };
        let space_watchers: Vec<i64> = sqlx::query_scalar(
            "SELECT w.user_id FROM wiki_space_watchers w JOIN wiki_pages p ON p.space_id = w.space_id WHERE p.id = $1",
        )
        .bind(page)
        .fetch_all(&self.db)
        .await?;
        let mut targets: Vec<i64> = Vec::new();
        for target in mentioned.iter().chain(&watchers).chain(&space_watchers) {
            if !targets.contains(target) {
                targets.push(*target);
            }
        }
        for target in &targets {
            if *target == author || self.page_role(page, *target).await? == 0 {
                continue;
            }
            let kind = if mentioned.contains(target) {
                "mention"
            } else {
                "page"
            };
            self.tell(*target, kind, &name, title, page).await?;
        }
        Ok(())
    }
}
