use sqlx::FromRow;

use super::locator::{Place, document, locate};
use super::store::NewDoc;
use super::text::chunks;
use super::{Kind, Search};
use crate::Result;

#[derive(FromRow)]
struct PageRow {
    space_id: i64,
    title: String,
    search_text: String,
    author: Option<i64>,
    edited_at: i64,
    space_name: String,
    live: bool,
    restricted: bool,
}

impl Search {
    pub(super) async fn index_wiki(&self, id: i64) -> Result<()> {
        let row: Option<PageRow> = sqlx::query_as(
            "SELECT p.space_id, p.title, p.search_text,
                    coalesce(p.last_editor_id, p.owner_id) AS author,
                    coalesce(p.last_edited_at, p.updated_at) AS edited_at,
                    s.name AS space_name,
                    (p.state = 'current' AND s.state = 'current' AND p.published_version IS NOT NULL) AS live,
                    EXISTS (
                        WITH RECURSIVE chain AS (
                            SELECT id, parent_id FROM wiki_pages WHERE id = p.id
                            UNION ALL
                            SELECT q.id, q.parent_id FROM wiki_pages q JOIN chain c ON q.id = c.parent_id
                        ) SELECT 1 FROM wiki_restrictions r JOIN chain c ON r.page_id = c.id
                    ) AS restricted
             FROM wiki_pages p JOIN wiki_spaces s ON s.id = p.space_id WHERE p.id = $1",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await?;
        let Some(row) = row.filter(|row| row.live) else {
            return self.drop_doc(Kind::Wiki, id).await;
        };
        let locators = if row.restricted {
            vec![document(Kind::Wiki, id)]
        } else {
            vec![locate(Place::Space, row.space_id)]
        };
        let doc_id = self
            .store_doc(&NewDoc {
                kind: Kind::Wiki,
                ref_id: id,
                title: row.title.clone(),
                path: row.space_name.clone(),
                author_id: row.author,
                modified_at: row.edited_at,
                locators: locators.clone(),
            })
            .await?;
        self.store_chunks(doc_id, Kind::Wiki, &locators, &chunks(&row.search_text))
            .await
    }

    pub(super) async fn expand_wiki_page(&self, id: i64) -> Result<()> {
        sqlx::query(
            "WITH RECURSIVE d AS (
                 SELECT id FROM wiki_pages WHERE parent_id = $1
                 UNION ALL
                 SELECT p.id FROM wiki_pages p JOIN d ON p.parent_id = d.id
             ) SELECT search_touch(2::smallint, id, 1::smallint, 0::smallint, 0) FROM d",
        )
        .bind(id)
        .execute(&self.db)
        .await?;
        self.index_wiki(id).await
    }

    pub(super) async fn expand_wiki_space(&self, space: i64) -> Result<()> {
        sqlx::query(
            "SELECT search_touch(2::smallint, id, 1::smallint, 0::smallint, 0)
             FROM wiki_pages WHERE space_id = $1",
        )
        .bind(space)
        .execute(&self.db)
        .await?;
        Ok(())
    }
}
