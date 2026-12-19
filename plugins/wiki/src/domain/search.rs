use super::Wiki;
use super::model::{Hit, HitFilter};
use crate::{Error, Result};

pub const MAX_HITS: i64 = 50;

fn tsquery(term: &str) -> Option<String> {
    let words: Vec<String> = term
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .take(12)
        .map(|w| format!("{}:*", w.to_lowercase()))
        .collect();
    (!words.is_empty()).then(|| words.join(" & "))
}

impl Wiki {
    pub async fn search(
        &self,
        user: i64,
        query: &str,
        filter: &HitFilter,
        limit: i64,
    ) -> Result<Vec<Hit>> {
        if query.chars().count() > 200 {
            return Err(Error::invalid("q", "use at most 200 characters"));
        }
        let Some(query) = tsquery(query) else {
            return self.filtered_only(user, filter, limit).await;
        };
        Ok(sqlx::query_as(
            "SELECT p.id, p.space_id, s.key AS space_key, s.name AS space_name, p.title, p.emoji,
                    ts_headline('simple', p.search_text, to_tsquery('simple', $2),
                        'MaxWords=28, MinWords=10, MaxFragments=1, StartSel=\u{1}, StopSel=\u{2}') AS excerpt,
                    le.display_name AS last_editor, p.last_edited_at,
                    (ts_rank(p.tsv, to_tsquery('simple', $2)) + CASE WHEN lower(p.title) LIKE lower($7) THEN 1 ELSE 0 END)::float4 AS rank
             FROM wiki_pages p JOIN wiki_spaces s ON s.id = p.space_id LEFT JOIN users le ON le.id = p.last_editor_id
             WHERE p.tsv @@ to_tsquery('simple', $2) AND p.state = 'current' AND s.state = 'current'
               AND p.published_version IS NOT NULL AND wiki_page_role(p.id, $1) > 0
               AND ($3::bigint IS NULL OR p.space_id = $3)
               AND ($4::text IS NULL OR EXISTS (SELECT 1 FROM wiki_labels l WHERE l.page_id = p.id AND l.label = $4))
               AND ($5::bigint IS NULL OR p.last_editor_id = $5)
               AND ($6::bigint IS NULL OR p.last_edited_at >= $6)
             ORDER BY rank DESC, p.last_edited_at DESC NULLS LAST LIMIT $8",
        )
        .bind(user)
        .bind(&query)
        .bind(filter.space_id)
        .bind(filter.label.as_deref())
        .bind(filter.author_id)
        .bind(filter.since)
        .bind(format!("{}%", query.split(':').next().unwrap_or_default()))
        .bind(limit.clamp(1, MAX_HITS))
        .fetch_all(&self.db)
        .await?)
    }

    async fn filtered_only(&self, user: i64, filter: &HitFilter, limit: i64) -> Result<Vec<Hit>> {
        let any = filter.space_id.is_some()
            || filter.label.is_some()
            || filter.author_id.is_some()
            || filter.since.is_some();
        if !any {
            return Ok(Vec::new());
        }
        Ok(sqlx::query_as(
            "SELECT p.id, p.space_id, s.key AS space_key, s.name AS space_name, p.title, p.emoji,
                    left(p.search_text, 160) AS excerpt, le.display_name AS last_editor, p.last_edited_at, 0::float4 AS rank
             FROM wiki_pages p JOIN wiki_spaces s ON s.id = p.space_id LEFT JOIN users le ON le.id = p.last_editor_id
             WHERE p.state = 'current' AND s.state = 'current' AND p.published_version IS NOT NULL
               AND wiki_page_role(p.id, $1) > 0
               AND ($2::bigint IS NULL OR p.space_id = $2)
               AND ($3::text IS NULL OR EXISTS (SELECT 1 FROM wiki_labels l WHERE l.page_id = p.id AND l.label = $3))
               AND ($4::bigint IS NULL OR p.last_editor_id = $4)
               AND ($5::bigint IS NULL OR p.last_edited_at >= $5)
             ORDER BY p.last_edited_at DESC NULLS LAST LIMIT $6",
        )
        .bind(user)
        .bind(filter.space_id)
        .bind(filter.label.as_deref())
        .bind(filter.author_id)
        .bind(filter.since)
        .bind(limit.clamp(1, MAX_HITS))
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn find_pages(&self, user: i64, term: &str, limit: i64) -> Result<Vec<Hit>> {
        let pattern = format!("%{}%", term.trim().to_lowercase());
        Ok(sqlx::query_as(
            "SELECT p.id, p.space_id, s.key AS space_key, s.name AS space_name, p.title, p.emoji,
                    '' AS excerpt, NULL::text AS last_editor, p.last_edited_at, 0::float4 AS rank
             FROM wiki_pages p JOIN wiki_spaces s ON s.id = p.space_id
             WHERE p.state = 'current' AND s.state = 'current' AND p.published_version IS NOT NULL
               AND lower(p.title) LIKE $2 AND wiki_page_role(p.id, $1) > 0
             ORDER BY (lower(p.title) LIKE $3) DESC, p.last_edited_at DESC NULLS LAST LIMIT $4",
        )
        .bind(user)
        .bind(&pattern)
        .bind(format!("{}%", term.trim().to_lowercase()))
        .bind(limit.clamp(1, MAX_HITS))
        .fetch_all(&self.db)
        .await?)
    }
}
