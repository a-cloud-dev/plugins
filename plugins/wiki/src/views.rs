use acloud::blobs::Blob;
use acloud::pages::{Answer, Picture, Presentation, show};
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::{Access, Role};
use crate::attachments::{self, AttachmentRow};
use crate::comments::{self, CommentRow};
use crate::content::{self, DraftView, OtherDraft};
use crate::diff::DiffLine;
use crate::document::UPLOAD;
use crate::frame::{Frame, SpaceView};
use crate::grants::GrantRow;
use crate::home::Recent;
use crate::names::{Names, PersonRef};
use crate::removal::Removed;
use crate::search::{Filter, Hit};
use crate::social::{self, Mark, ReactionRow};
use crate::tables::{Attachment, PageMark, WikiPage};
use crate::templates::TemplateRow;
use crate::tree::Node;
use crate::versions::VersionRow;
use crate::{document, restrictions, tree};

#[acloud::view]
pub struct Home {
    pub frame: Frame,
    pub visited: Vec<Recent>,
    pub starred: Vec<Recent>,
    pub updated: Vec<Recent>,
    pub drafts: Vec<Recent>,
}

#[acloud::view]
pub struct Spaces {
    pub frame: Frame,
    pub query: String,
    pub archived: bool,
    pub found: Vec<SpaceView>,
}

#[data]
pub struct PageInfo {
    pub id: Id,
    pub title: String,
    pub emoji: String,
    pub cover: String,
    pub state: String,
    pub published: bool,
    pub version: i32,
    pub owner: PersonRef,
    pub editor: Option<PersonRef>,
    pub edited_at: Option<Timestamp>,
    pub role: Role,
    pub starred: bool,
    pub watching: bool,
    pub restricted: bool,
    pub draft: bool,
    pub news_since: Option<i32>,
    pub readers: i64,
    pub home: bool,
}

#[data]
pub struct Backlink {
    pub id: Id,
    pub title: String,
}

#[acloud::view]
pub struct WikiPageView {
    pub frame: Frame,
    pub page: PageInfo,
    pub doc: Value,
    pub images: Vec<Picture>,
    pub children: Vec<Node>,
    pub labels: Vec<String>,
    pub known_labels: Vec<String>,
    pub reactions: Vec<ReactionRow>,
    pub backlinks: Vec<Backlink>,
    pub attachments: Vec<AttachmentRow>,
    pub comments: Vec<CommentRow>,
    pub comments_cut: bool,
}

#[acloud::view]
pub struct EditPage {
    pub frame: Frame,
    pub id: Id,
    pub draft: DraftView,
    pub published: bool,
    pub images: Vec<Picture>,
    pub others: Vec<OtherDraft>,
}

#[acloud::view]
pub struct History {
    pub frame: Frame,
    pub id: Id,
    pub title: String,
    pub role: Role,
    pub current: i32,
    pub versions: Vec<VersionRow>,
    pub shown: Option<ShownVersion>,
    pub compared: Option<Comparison>,
}

#[data]
pub struct ShownVersion {
    pub number: i32,
    pub title: String,
    pub doc: Value,
    pub images: Vec<ShownPicture>,
}

#[data]
pub struct ShownPicture {
    pub src: String,
    pub file: String,
}

#[data]
pub struct Comparison {
    pub from: i32,
    pub to: i32,
    pub lines: Vec<DiffLine>,
}

#[acloud::view]
pub struct Search {
    pub frame: Frame,
    pub filter: Filter,
    pub place: Option<Backlink>,
    pub hits: Vec<Hit>,
    pub labels: Vec<String>,
    pub editors: Vec<PersonRef>,
}

#[acloud::view]
pub struct SpacePages {
    pub frame: Frame,
}

#[acloud::view]
pub struct Trash {
    pub frame: Frame,
    pub trashed: Vec<Removed>,
    pub archived: Vec<Removed>,
}

#[acloud::view]
pub struct Settings {
    pub frame: Frame,
    pub grants: Vec<GrantRow>,
    pub templates: Vec<TemplateRow>,
}

#[acloud::view]
pub struct ExportFiles {
    pub frame: Frame,
    pub title: String,
    pub back: String,
    pub pages: i64,
    pub part: i64,
    pub parts: i64,
    pub markdown: String,
    pub html: String,
}

fn blob_of(one: &Attachment) -> Blob {
    Blob {
        id: one.blob.clone(),
        name: one.name.clone(),
        media_type: one.media_type.clone(),
        size: u64::try_from(one.size).unwrap_or_default(),
    }
}

pub fn pictures(held: &[Attachment]) -> Vec<Picture> {
    let pictures = held
        .iter()
        .filter(|one| attachments::is_picture(&one.media_type));
    pictures
        .map(|one| Picture {
            src: format!("{UPLOAD}{}", one.blob),
            file: format!("picture-{}", one.id),
        })
        .collect()
}

pub fn with_files(mut answer: Answer, held: &[Attachment], downloads: bool) -> Answer {
    for one in held {
        let blob = blob_of(one);
        if attachments::is_picture(&one.media_type) {
            answer = answer.file(&format!("picture-{}", one.id), &blob, Presentation::Inline);
        }
        if downloads {
            answer = answer.file(&format!("file-{}", one.id), &blob, Presentation::Download);
        }
    }
    answer
}

fn marked(page: Id, me: &str) -> Result<Vec<PageMark>> {
    PageMark::query()
        .filter(PageMark::PAGE.eq(page))
        .filter(PageMark::PERSON.eq(me))
        .all()
}

fn info(
    access: &Access,
    page: &WikiPage,
    role: Role,
    space: &Option<SpaceView>,
) -> Result<PageInfo> {
    let names = Names::of(
        [Some(&page.owner), page.editor.as_ref()]
            .into_iter()
            .flatten(),
    )?;
    let marks = marked(page.id, access.me())?;
    let has = |mark: Mark| marks.iter().any(|found| found.kind == mark.name());
    Ok(PageInfo {
        id: page.id,
        title: page.title.clone(),
        emoji: page.emoji.clone(),
        cover: page.cover.clone(),
        state: page.state.clone(),
        published: page.published.is_some(),
        version: page.published.unwrap_or(0),
        owner: names.person(&page.owner),
        editor: page.editor.as_ref().map(|person| names.person(person)),
        edited_at: page.edited_at,
        role,
        starred: has(Mark::Star),
        watching: has(Mark::Watch),
        restricted: restrictions::is_restricted(page)?,
        draft: content::has_draft(page.id, access.me())?,
        news_since: social::news_since(page.id, access.me())?,
        readers: social::record_visit(page.id, access.me())?,
        home: space.as_ref().and_then(|space| space.home) == Some(page.id),
    })
}

fn backlinks(access: &Access, page: Id) -> Result<Vec<Backlink>> {
    let rows: Vec<(Id, String)> = access
        .ask(crate::visible!(
            "SELECT p.id, p.title FROM page_link l JOIN wiki_page p ON p.id = l.source
             WHERE l.target = $5 AND p.state = 'current' AND ",
            crate::may_see!(),
            " ORDER BY lower(p.title), p.id LIMIT 50"
        ))
        .bind(page)
        .rows()?;
    let shown = rows.into_iter().map(|(id, title)| Backlink { id, title });
    Ok(shown.collect())
}

pub fn page(access: &Access, id: Id) -> Result<Answer> {
    let found = access.page(id, Role::View)?;
    let page = found.page;
    let frame = Frame::on_page(access, &page)?;
    let held = attachments::of(id)?;
    let children = if page.state == "current" {
        tree::children(access, page.space, Some(id))?
    } else {
        Vec::new()
    };
    let (comments, comments_cut) = comments::list(id, access.me())?;
    let answer = show(&WikiPageView {
        page: info(access, &page, found.role, &frame.space)?,
        doc: content::shown_doc(access, &page)?,
        images: pictures(&held),
        children,
        labels: social::labels(id)?,
        known_labels: social::known_labels(access, Some(page.space))?,
        reactions: social::reactions(id, access.me())?,
        backlinks: backlinks(access, id)?,
        attachments: attachments::rows(&held)?,
        comments,
        comments_cut,
        frame,
    })?;
    let live = ["comments", "comments_cut", "page", "frame", "doc", "images"];
    Ok(with_files(answer, &held, true).watch(Subject::new("space", page.space), &live))
}

pub fn edit(access: &Access, id: Id) -> Result<Answer> {
    let page = access.editable(id)?.page;
    let held = attachments::of(id)?;
    let others = content::other_drafts(id, access.me())?;
    let names = Names::of(others.iter().map(|(person, _)| person))?;
    let answer = show(&EditPage {
        frame: Frame::on_page(access, &page)?,
        id,
        draft: content::edit_state(access, &page)?,
        published: page.published.is_some(),
        images: pictures(&held),
        others: others
            .into_iter()
            .map(|(person, updated_at)| OtherDraft {
                person: names.name(&person),
                updated_at,
            })
            .collect(),
    })?;
    Ok(with_files(answer, &held, false))
}

pub fn found_pictures(held: &[Attachment], doc: &Value) -> Vec<ShownPicture> {
    let used = document::extract(doc).uploads;
    pictures(held)
        .into_iter()
        .filter(|one| used.iter().any(|blob| one.src.ends_with(blob.as_str())))
        .map(|one| ShownPicture {
            src: one.src,
            file: one.file,
        })
        .collect()
}
