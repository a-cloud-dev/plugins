use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::access::{Access, Role};
use crate::language::{pick, refuse};
use crate::pages::{Look, Place, blank_if_missing, clean_title, insert_published, require_place};
use crate::tables::{NewPageLabel, PageLabel, WikiPage};
use crate::{attachments, blog, content, guards, index};

const MOST_COPIED: usize = 200;

#[data]
pub struct MoveInput {
    pub space: Id,
    #[serde(default)]
    pub parent: Option<Id>,
    #[serde(default)]
    pub before: Option<Id>,
}

#[data]
pub struct CopyInput {
    pub space: Id,
    #[serde(default)]
    pub parent: Option<Id>,
    #[serde(default)]
    pub children: bool,
    #[serde(default)]
    pub start: String,
    #[serde(default)]
    pub find: String,
    #[serde(default)]
    pub with: String,
}

impl CopyInput {
    fn renamed(&self, title: &str) -> String {
        let changed = match self.find.trim() {
            "" => title.to_owned(),
            find => title.replace(find, self.with.trim()),
        };
        let whole = format!("{} {}", self.start.trim(), changed.trim());
        let kept = match whole.trim() {
            "" => title,
            whole => whole,
        };
        kept.chars().take(250).collect()
    }

    fn first(&self, title: &str, german: bool) -> String {
        let renamed = self.renamed(title);
        if renamed != title {
            return renamed;
        }
        let prefix = pick(german, "Kopie von", "Copy of");
        format!("{prefix} {title}").chars().take(250).collect()
    }
}

fn is_inside(candidate: Id, ancestor: Id) -> Result<bool> {
    let found: Option<(bool,)> = statement(
        "WITH RECURSIVE up AS (
             SELECT id, parent FROM wiki_page WHERE id = $1
             UNION ALL SELECT p.id, p.parent FROM wiki_page p JOIN up ON p.id = up.parent)
         SELECT EXISTS (SELECT 1 FROM up WHERE id = $2)",
    )
    .bind(candidate)
    .bind(ancestor)
    .one()?;
    Ok(found.is_some_and(|(inside,)| inside))
}

fn hold(page: &WikiPage, to: Id) -> Result<()> {
    let spaces = json!([page.space, to]);
    let _held: Vec<(Id,)> = statement(
        "SELECT id FROM space WHERE id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
         ORDER BY id FOR UPDATE",
    )
    .bind(Json(spaces))
    .rows()?;
    let now = WikiPage::get(page.id)?;
    if now.space == page.space && now.parent == page.parent {
        return Ok(());
    }
    Err(refuse(
        "Someone moved this page just now. Try again",
        "Jemand hat diese Seite gerade verschoben. Versuche es noch einmal",
    ))
}

fn change_space(page: &WikiPage, to: Id) -> Result<()> {
    if page.space == to {
        return Ok(());
    }
    statement(
        "WITH RECURSIVE sub AS (
             SELECT id FROM wiki_page WHERE id = $1
             UNION ALL SELECT p.id FROM wiki_page p JOIN sub ON p.parent = sub.id)
         UPDATE wiki_page SET space = $2 WHERE id IN (SELECT id FROM sub)",
    )
    .bind(page.id)
    .bind(to)
    .execute()?;
    statement(
        "UPDATE space SET home_page = NULL WHERE id = $1 AND home_page IN (
             SELECT id FROM wiki_page WHERE space = $2)",
    )
    .bind(page.space)
    .bind(to)
    .execute()?;
    crate::live::tree_changed(to)
}

fn renumber(page: Id, input: &MoveInput) -> Result<()> {
    let rows: Vec<(i64,)> = statement(
        "SELECT id FROM wiki_page WHERE space = $1 AND parent IS NOT DISTINCT FROM $2 AND id <> $3 AND NOT is_post
         ORDER BY position, id LIMIT 5000",
    )
    .bind(input.space)
    .bind(input.parent)
    .bind(page)
    .rows()?;
    let mut order: Vec<i64> = rows.into_iter().map(|(id,)| id).collect();
    let at = input
        .before
        .and_then(|before| order.iter().position(|id| *id == before.get()))
        .unwrap_or(order.len());
    order.insert(at, page.get());
    statement(
        "UPDATE wiki_page p SET position = v.place * 10
         FROM (SELECT value::bigint AS id, row_number() OVER () AS place FROM jsonb_array_elements_text($1)) v
         WHERE p.id = v.id AND p.position <> v.place * 10",
    )
    .bind(Json(json!(order)))
    .execute()?;
    Ok(())
}

pub fn move_page(access: &Access, id: Id, input: &MoveInput) -> Result<()> {
    let page = access.editable(id)?.page;
    let place = Place {
        space: input.space,
        parent: input.parent,
    };
    require_place(access, place)?;
    if page.is_post && input.parent.is_some() {
        return Err(refuse(
            "A post stays in the blog. Copy it to make a page of it",
            "Ein Beitrag bleibt im Blog. Kopiere ihn, um eine Seite daraus zu machen",
        ));
    }
    hold(&page, input.space)?;
    if let Some(parent) = input.parent
        && is_inside(parent, id)?
    {
        return Err(refuse(
            "A page cannot move into itself",
            "Eine Seite kann nicht in sich selbst verschoben werden",
        ));
    }
    let is_same_place = page.space == input.space && page.parent == input.parent;
    if page.space != input.space {
        guards::require_branch(access, id, guards::Drafts::Refused)?;
    }
    if !is_same_place {
        statement("UPDATE wiki_page SET parent = $2 WHERE id = $1")
            .bind(id)
            .bind(input.parent)
            .execute()?;
        change_space(&page, input.space)?;
        guards::rebuild(id)?;
        let below = guards::subtree(id)?;
        crate::rooms::align(&below)?;
        index::refresh(&below)?;
    }
    if !page.is_post {
        renumber(id, input)?;
    }
    crate::live::tree_changed(page.space)
}

pub fn copy(access: &Access, id: Id, input: &CopyInput) -> Result<Id> {
    let source = access.page(id, Role::View)?.page;
    let place = Place {
        space: input.space,
        parent: input.parent,
    };
    require_place(access, place)?;
    let title = clean_title(&input.first(&source.title, access.german()))?;
    let mut waiting = vec![(source, place, title)];
    let mut made = Vec::new();
    while let Some((page, place, title)) = waiting.pop() {
        if made.len() == MOST_COPIED {
            return Err(refuse(
                "At most 200 pages can be copied at once",
                "Höchstens 200 Seiten können auf einmal kopiert werden",
            ));
        }
        let new = copy_one(access, &page, place, &title)?;
        made.push(new);
        if input.children {
            let below = Place {
                space: place.space,
                parent: Some(new),
            };
            let children = readable_children(access, page.id)?;
            waiting.extend(children.into_iter().rev().map(|child| {
                let title = input.renamed(&child.title);
                (child, below, title)
            }));
        }
    }
    index::refresh(&made)?;
    crate::live::tree_changed(input.space)?;
    made.first().copied().ok_or_else(Error::not_found)
}

fn readable_children(access: &Access, page: Id) -> Result<Vec<WikiPage>> {
    let rows: Vec<(Id,)> = access
        .ask(crate::visible!(
            "SELECT p.id FROM wiki_page p WHERE p.parent = $5 AND p.state = 'current'
             AND p.published IS NOT NULL AND ",
            crate::may_see!(),
            " ORDER BY p.position, p.id LIMIT 500"
        ))
        .bind(page)
        .rows()?;
    rows.into_iter().map(|(id,)| WikiPage::get(id)).collect()
}

fn copy_one(access: &Access, page: &WikiPage, place: Place, title: &str) -> Result<Id> {
    let doc = blank_if_missing(content::published_doc(page)?);
    let look = Look {
        title,
        emoji: &page.emoji,
    };
    let made = insert_published(access.me(), place, look, &doc)?;
    if page.is_post {
        blog::make(&WikiPage::get(made)?, Some(Timestamp::now()))?;
    }
    let cover = attachments::copy_all(page.id, made, &page.cover)?;
    statement("UPDATE wiki_page SET cover = $2, cover_at = $3 WHERE id = $1")
        .bind(made)
        .bind(cover)
        .bind(page.cover_at)
        .execute()?;
    let labels = PageLabel::query()
        .filter(PageLabel::PAGE.eq(page.id))
        .all()?;
    PageLabel::insert_all(labels.into_iter().map(|label| NewPageLabel {
        page: made,
        label: label.label,
    }))?;
    Ok(made)
}
