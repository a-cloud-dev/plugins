use sqlx::FromRow;
use sqlx::Row;
use sqlx::postgres::PgRow;

use super::Chat;
use super::event::{EVENT_COLUMNS, StoredEvent};
use super::read::Timeline;
use crate::Result;

const MAX_PAGE: i64 = 100;
const RECURSION_DEPTH: i32 = 3;

#[derive(Clone, Debug)]
pub struct RelationQuery {
    pub room_id: String,
    pub user_id: i64,
    pub target: String,
    pub rel_type: Option<String>,
    pub event_type: Option<String>,
    pub backward: bool,
    pub from: Option<i64>,
    pub to: Option<i64>,
    pub limit: i64,
    pub recurse: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThreadRoot {
    pub root: StoredEvent,
    pub latest: StoredEvent,
    pub count: i64,
    pub participated: bool,
    pub activity_pos: i64,
}

const RELATED: &str = "WITH RECURSIVE tree(event_id, depth) AS ( \
       SELECT $3::text, 0 \
       UNION ALL \
       SELECT e.event_id, t.depth + 1 FROM chat_events e JOIN tree t \
         ON e.content->'m.relates_to'->>'event_id' = t.event_id \
       WHERE e.room_id = $1 AND t.depth < $4) \
     SELECT {columns} FROM chat_events e JOIN tree t ON t.event_id = e.event_id AND t.depth > 0 \
     JOIN chat_visibility_spans s ON s.room_id = e.room_id AND s.user_id = $2 \
       AND e.stream_pos >= s.from_pos AND (s.to_pos IS NULL OR e.stream_pos <= s.to_pos) \
     WHERE e.room_id = $1 \
       AND ($5::text IS NULL OR e.content->'m.relates_to'->>'rel_type' = $5) \
       AND ($6::text IS NULL OR e.event_type = $6) \
       AND e.stream_pos > $7 AND e.stream_pos < $8 \
     ORDER BY e.stream_pos {order} LIMIT $9";

impl FromRow<'_, PgRow> for ThreadRoot {
    fn from_row(row: &PgRow) -> sqlx::Result<Self> {
        Ok(Self {
            root: super::event::stored_from(row, "r_")?,
            latest: super::event::stored_from(row, "l_")?,
            count: row.try_get("count")?,
            participated: row.try_get("participated")?,
            activity_pos: row.try_get("activity_pos")?,
        })
    }
}

impl Chat {
    pub async fn relations(&self, query: &RelationQuery) -> Result<Timeline> {
        let limit = query.limit.clamp(1, MAX_PAGE);
        let order = if query.backward { "DESC" } else { "ASC" };
        let sql = RELATED
            .replace("{columns}", EVENT_COLUMNS)
            .replace("{order}", order);
        let (low, high) = if query.backward {
            (query.to.unwrap_or(0), query.from.unwrap_or(i64::MAX))
        } else {
            (query.from.unwrap_or(0), query.to.unwrap_or(i64::MAX))
        };
        let mut events: Vec<StoredEvent> = sqlx::query_as(&sql)
            .bind(&query.room_id)
            .bind(query.user_id)
            .bind(&query.target)
            .bind(if query.recurse { RECURSION_DEPTH } else { 1 })
            .bind(&query.rel_type)
            .bind(&query.event_type)
            .bind(low)
            .bind(high)
            .bind(limit + 1)
            .fetch_all(&self.db)
            .await?;
        let has_more = i64::try_from(events.len()).is_ok_and(|found| found > limit);
        events.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
        Ok(Timeline { events, has_more })
    }

    pub async fn threads(
        &self,
        room_id: &str,
        user_id: i64,
        user_mxid: &str,
        only_participated: bool,
        before: Option<i64>,
        limit: i64,
    ) -> Result<(Vec<ThreadRoot>, bool)> {
        let limit = limit.clamp(1, MAX_PAGE);
        let columns = super::event::prefixed_columns("root", "r_");
        let latest = super::event::prefixed_columns("last", "l_");
        let sql = format!(
            "WITH replies AS ( \
               SELECT c.content->'m.relates_to'->>'event_id' AS root_id, count(*) AS count, \
                      max(c.stream_pos) AS activity_pos, \
                      bool_or(c.sender = $6) AS participated \
               FROM chat_events c \
               WHERE c.room_id = $1 AND c.content->'m.relates_to'->>'rel_type' = 'm.thread' \
               GROUP BY 1) \
             SELECT {columns}, {latest}, replies.count, replies.activity_pos, \
                    (replies.participated OR root.sender = $6) AS participated \
             FROM replies JOIN chat_events root ON root.event_id = replies.root_id AND root.room_id = $1 \
             JOIN chat_events last ON last.room_id = $1 AND last.stream_pos = replies.activity_pos \
             JOIN chat_visibility_spans s ON s.room_id = root.room_id AND s.user_id = $2 \
               AND root.stream_pos >= s.from_pos AND (s.to_pos IS NULL OR root.stream_pos <= s.to_pos) \
             WHERE replies.activity_pos < $3 \
               AND (NOT $4 OR replies.participated OR root.sender = $6) \
             ORDER BY replies.activity_pos DESC LIMIT $5"
        );
        let mut roots: Vec<ThreadRoot> = sqlx::query_as(&sql)
            .bind(room_id)
            .bind(user_id)
            .bind(before.unwrap_or(i64::MAX))
            .bind(only_participated)
            .bind(limit + 1)
            .bind(user_mxid)
            .fetch_all(&self.db)
            .await?;
        let more = i64::try_from(roots.len()).is_ok_and(|found| found > limit);
        roots.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
        Ok((roots, more))
    }
}
