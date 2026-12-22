use sqlx::FromRow;

use super::locator::{Place, locate};
use super::store::NewDoc;
use super::text::chunks;
use super::{Kind, Search};
use crate::Result;

const MAX_COMMENTS: i64 = 500;

#[derive(FromRow)]
struct IssueRow {
    project_id: i64,
    number: i64,
    summary: String,
    description_text: String,
    reporter_id: Option<i64>,
    updated_at: i64,
    project_key: String,
    project_name: String,
}

impl Search {
    pub(super) async fn index_issue(&self, id: i64) -> Result<()> {
        let row: Option<IssueRow> = sqlx::query_as(
            "SELECT i.project_id, i.number, i.summary, i.description_text, i.reporter_id,
                    i.updated_at, p.key AS project_key, p.name AS project_name
             FROM issues i JOIN projects p ON p.id = i.project_id WHERE i.id = $1",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await?;
        let Some(row) = row else {
            return self.drop_doc(Kind::Issue, id).await;
        };
        let comments: Vec<String> = sqlx::query_scalar(
            "SELECT body_text FROM issue_comments WHERE issue_id = $1 ORDER BY id LIMIT $2",
        )
        .bind(id)
        .bind(MAX_COMMENTS)
        .fetch_all(&self.db)
        .await?;
        let locators = vec![locate(Place::Project, row.project_id)];
        let doc_id = self
            .store_doc(&NewDoc {
                kind: Kind::Issue,
                ref_id: id,
                title: format!("{}-{} {}", row.project_key, row.number, row.summary),
                path: row.project_name.clone(),
                author_id: row.reporter_id,
                modified_at: row.updated_at,
                locators: locators.clone(),
            })
            .await?;
        let mut bodies = chunks(&format!("{}\n\n{}", row.summary, row.description_text));
        for comment in &comments {
            bodies.extend(chunks(comment));
        }
        self.store_chunks(doc_id, Kind::Issue, &locators, &bodies)
            .await
    }

    pub(super) async fn expand_project(&self, project: i64) -> Result<()> {
        sqlx::query(
            "SELECT search_touch(3::smallint, id, 1::smallint, 0::smallint, 0)
             FROM issues WHERE project_id = $1",
        )
        .bind(project)
        .execute(&self.db)
        .await?;
        Ok(())
    }
}
