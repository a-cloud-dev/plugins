use acloud::prelude::*;
use acloud::serde_json::json;

use crate::access::{Access, Role};
use crate::inputs::{Asked, PlaceQuery};

#[data]
pub struct Found {
    pub id: Id,
    pub title: String,
    pub above: String,
    pub space: String,
    pub space_id: Id,
}

type Row = (Id, String, String, String, Id);

fn found(rows: Vec<Row>) -> Vec<Found> {
    let shown = rows
        .into_iter()
        .map(|(id, title, above, space, space_id)| Found {
            id,
            title,
            above,
            space,
            space_id,
        });
    shown.collect()
}

pub fn by_title(access: &Access, asked: &Asked) -> Result<Vec<Found>> {
    let query: String = asked.q.trim().to_lowercase().chars().take(200).collect();
    let rows: Vec<Row> = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, CASE WHEN ",
            crate::sees!("q"),
            " THEN q.title ELSE '' END, s.name, s.id
             FROM wiki_page p JOIN space s ON s.id = p.space LEFT JOIN wiki_page q ON q.id = p.parent
             WHERE p.state = 'current' AND s.archived_at IS NULL AND p.published IS NOT NULL
               AND strpos(lower(p.title), $5) > 0 AND ",
            crate::may_see!(),
            "
             ORDER BY lower(p.title) = $5 DESC, s.id IS NOT DISTINCT FROM $6 DESC,
               starts_with(lower(p.title), $5) DESC, p.edited_at DESC, p.id LIMIT 50"
        ))
        .bind(query)
        .bind(asked.near.parse::<i64>().ok())
        .rows()?;
    Ok(found(rows))
}

pub fn places(access: &Access, asked: &PlaceQuery) -> Result<Vec<Found>> {
    let query: String = asked.q.trim().to_lowercase().chars().take(200).collect();
    let rows: Vec<Row> = access
        .ask(crate::visible_with!(
            "down AS (SELECT $7::bigint AS id UNION ALL SELECT w.id FROM wiki_page w JOIN down ON w.parent = down.id)
             SELECT p.id, p.title, CASE WHEN ",
            crate::sees!("q"),
            " THEN q.title ELSE '' END, s.name, s.id
             FROM wiki_page p JOIN space s ON s.id = p.space LEFT JOIN wiki_page q ON q.id = p.parent
             WHERE p.state = 'current' AND s.archived_at IS NULL AND p.published IS NOT NULL AND NOT p.is_post
               AND strpos(lower(p.title), $5) > 0
               AND p.space = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($8)))
               AND p.id NOT IN (SELECT id FROM down WHERE id IS NOT NULL)
               AND (p.owner = $1 OR p.space IN (SELECT id FROM my_admin) OR NOT EXISTS (
                   SELECT 1 FROM guard g WHERE g.page = p.id AND g.kind = 'edit'
                     AND g.restriction NOT IN (SELECT id FROM my_key)))
               AND ",
            crate::may_see!(),
            " ORDER BY lower(p.title) = $5 DESC, s.id IS NOT DISTINCT FROM $6 DESC,
               starts_with(lower(p.title), $5) DESC, p.edited_at DESC, p.id LIMIT 9"
        ))
        .bind(query)
        .bind(asked.near)
        .bind(asked.moving)
        .bind(Json(json!(access.spaces_with(Role::Edit))))
        .rows()?;
    Ok(found(rows))
}
