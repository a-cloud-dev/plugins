use acloud::blobs::Blob;
use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;
use acloud::serde_json::{Value, from_value, json};

use crate::access::{Access, Role};
use crate::asking::AskRow;
use crate::attachments::{self, AttachmentRow};
use crate::blog::Post;
use crate::comments::{CommentRow, Remarks};
use crate::content::{self, DraftView, OtherDraft};
use crate::diff::DiffLine;
use crate::document::UPLOAD;
use crate::fills::{self, Fill, Offer};
use crate::frame::{Frame, SpaceView};
use crate::grants::GrantRow;
use crate::home::{self, Recent};
use crate::names::{Names, PersonRef};
use crate::removal::Removed;
use crate::search::{Filter, Hit};
use crate::social::{self, ReactionRow};
use crate::standing::{self, Standing};
use crate::status::Status;
use crate::tables::{Attachment, WikiPage};
use crate::tasks::{TaskFilter, TaskRow};
use crate::templates::TemplateRow;
use crate::transfer::shown::TransferRow;
use crate::tree::Node;
use crate::versions::VersionRow;
use crate::{asking, covers, document, drafts, status, tree, versions};

const MOST_FIRST: usize = 100;

#[acloud::view]
pub struct Tasks {
    pub frame: Frame,
    pub filter: TaskFilter,
    pub tasks: Vec<TaskRow>,
    pub people: Vec<PersonRef>,
    pub authors: Vec<PersonRef>,
    pub labels: Vec<String>,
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
    pub with: Vec<PersonRef>,
    pub edited_at: Option<Timestamp>,
    pub posted_at: Option<Timestamp>,
    pub role: Role,
    pub starred: bool,
    pub watching: bool,
    pub following: Option<bool>,
    pub restricted: bool,
    pub draft: bool,
    pub news_since: Option<i32>,
    pub status: Option<Status>,
    pub me: String,
}

#[data]
pub struct Backlink {
    pub id: Id,
    pub title: String,
}

#[data]
pub struct SpaceHome {
    pub description: String,
    pub changed: Vec<Recent>,
    pub keepers: Vec<String>,
}

#[acloud::view]
pub struct WikiPageView {
    pub frame: Frame,
    pub page: PageInfo,
    pub doc: Value,
    pub images: Vec<ShownPicture>,
    pub children: Vec<Node>,
    pub labels: Vec<String>,
    pub commenting: bool,
    pub reactions: Vec<ReactionRow>,
    pub backlinks: Vec<Backlink>,
    pub attachments: Vec<AttachmentRow>,
    pub comments: Vec<CommentRow>,
    pub comments_cut: bool,
    pub banner: bool,
    pub home: Option<SpaceHome>,
    pub asks: Vec<AskRow>,
    pub blocks: Vec<Fill>,
}

#[acloud::view]
pub struct EditPage {
    pub frame: Frame,
    pub id: Id,
    pub me: String,
    pub draft: DraftView,
    pub published: bool,
    pub status: Option<Status>,
    pub images: Vec<ShownPicture>,
    pub others: Vec<OtherDraft>,
    pub blocks: Vec<Fill>,
    pub offers: Vec<Offer>,
}

#[acloud::view]
pub struct History {
    pub frame: Frame,
    pub id: Id,
    pub title: String,
    pub role: Role,
    pub current: i32,
    pub versions: Vec<VersionRow>,
    pub discarded: Option<Timestamp>,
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
    pub few: bool,
    pub labels: Vec<String>,
    pub editors: Vec<PersonRef>,
}

#[acloud::view]
pub struct SpacePages {
    pub frame: Frame,
}

#[acloud::view]
pub struct Blog {
    pub frame: Frame,
    pub drafts: Vec<Post>,
    pub posts: Vec<Post>,
    pub older: i64,
    pub has_more: bool,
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
pub struct ExportSpace {
    pub frame: Frame,
    pub recent: Vec<TransferRow>,
}

#[acloud::view]
pub struct ExportFiles {
    pub frame: Frame,
    pub above: Option<Id>,
    pub title: String,
    pub back: String,
    pub pages: i64,
    pub part: i64,
    pub parts: i64,
    pub markdown: String,
    pub html: String,
}

fn blob_of(one: &Attachment) -> Result<Blob> {
    let held =
        json!({"id": one.blob, "name": one.name, "media_type": one.media_type, "size": one.size});
    Ok(from_value(held)?)
}

pub fn pictures(held: &[Attachment]) -> Vec<ShownPicture> {
    let pictures = held
        .iter()
        .filter(|one| attachments::is_picture(&one.media_type));
    pictures
        .map(|one| ShownPicture {
            src: format!("{UPLOAD}{}", one.blob),
            file: format!("picture-{}", one.id),
        })
        .collect()
}

pub fn with_files(mut answer: Answer, held: &[Attachment], downloads: bool) -> Result<Answer> {
    for one in held {
        let blob = blob_of(one)?;
        if attachments::is_picture(&one.media_type) {
            answer = answer.file(&format!("picture-{}", one.id), &blob, Presentation::Inline);
        }
        if downloads {
            answer = answer.file(&format!("file-{}", one.id), &blob, Presentation::Download);
        }
    }
    Ok(answer)
}

fn info(
    access: &Access,
    page: &WikiPage,
    role: Role,
    names: &Names,
    with: &[(i32, String)],
    standing: &Standing,
) -> PageInfo {
    PageInfo {
        id: page.id,
        title: page.title.clone(),
        emoji: page.emoji.clone(),
        cover: page.cover.clone(),
        state: page.state.clone(),
        published: page.published.is_some(),
        version: page.published.unwrap_or(0),
        owner: names.person(&page.owner),
        editor: page.editor.as_ref().map(|person| names.person(person)),
        with: with.iter().map(|(_, one)| names.person(one)).collect(),
        edited_at: page.edited_at,
        posted_at: page.posted_at,
        role,
        starred: standing.starred,
        watching: standing.watching,
        following: standing.following,
        restricted: standing.restricted,
        draft: standing.draft,
        news_since: standing.news_since,
        status: standing.status.clone(),
        me: access.actor.name.clone(),
    }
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

fn home_of(access: &Access, frame: &Frame, page: Id) -> Result<Option<SpaceHome>> {
    let Some(space) = frame.space.as_ref().filter(|one| one.home == Some(page)) else {
        return Ok(None);
    };
    Ok(Some(SpaceHome {
        description: space.description.clone(),
        changed: home::changed(access, space.id, page, 6)?,
        keepers: home::keepers(space.id)?,
    }))
}

fn banner_of(frame: &Frame, page: &WikiPage) -> Result<Option<Blob>> {
    let space = frame.space.as_ref().filter(|one| one.home == Some(page.id));
    let colour = match page.cover.as_str() {
        "" => space.map(|space| space.colour.as_str()),
        name => covers::colour_of(name),
    };
    colour.map(covers::picture).transpose()
}

pub fn page(access: &Access, id: Id, comments: bool) -> Result<Answer> {
    let found = access.page(id, Role::View)?;
    let page = found.page;
    let frame = Frame::on_page(access, &page)?;
    let held = attachments::of(id)?;
    let mut children = if page.is_post && page.state == "current" {
        tree::children(access, page.space, Some(id))?
    } else if page.state == "current" {
        tree::below(access, &frame.tree, page.space, id)?
    } else {
        Vec::new()
    };
    if frame.space.as_ref().is_some_and(|one| one.home == Some(id)) {
        let first = frame.tree.iter().filter(|node| node.parent.is_none());
        children.extend(first.filter(|node| node.id != id).take(MOST_FIRST).cloned());
    }
    let remarks = Remarks::on(id, access.me())?;
    let standing = standing::of(id, access.me())?;
    let with = versions::co_authors(id, page.published)?;
    let own = [Some(&page.owner), page.editor.as_ref()]
        .into_iter()
        .flatten();
    let own = own.chain(with.iter().map(|(_, person)| person));
    let names = Names::of(remarks.people().chain(own))?;
    social::record_visit(id, access.me())?;
    let banner = banner_of(&frame, &page)?;
    let doc = content::shown_doc(access, &page)?;
    let answer = show(&WikiPageView {
        banner: banner.is_some(),
        home: home_of(access, &frame, id)?,
        asks: asking::waiting(access, &page, found.role)?,
        page: info(access, &page, found.role, &names, &with, &standing),
        blocks: fills::of(access, &page, &document::extract(&doc).blocks)?,
        doc,
        images: pictures(&held),
        children,
        labels: standing.labels,
        reactions: standing.reactions,
        backlinks: backlinks(access, id)?,
        attachments: attachments::rows(&held),
        comments_cut: remarks.are_cut,
        comments: remarks.shown(&names, access.me()),
        commenting: comments,
        frame,
    })?;
    let mut answer = with_files(answer, &held, true)?;
    if let Some(banner) = banner {
        answer = answer.file("banner", &banner, Presentation::Inline);
    }
    Ok(crate::live::with_page(answer, page.space, id))
}

pub fn edit(access: &Access, id: Id) -> Result<Answer> {
    let page = access.editable(id)?.page;
    let held = attachments::of(id)?;
    let others = drafts::others(id, access.me())?;
    let names = Names::of(others.iter().map(|(person, _)| person))?;
    let draft = content::edit_state(access, &page)?;
    let used = document::extract(&draft.doc).blocks;
    let answer = show(&EditPage {
        blocks: fills::of(access, &page, &used)?,
        offers: fills::offers(access, &page)?,
        frame: Frame::on_page(access, &page)?,
        me: access.me().to_owned(),
        id,
        draft,
        published: page.published.is_some(),
        status: status::of(id)?,
        images: pictures(&held),
        others: others
            .into_iter()
            .map(|(person, updated_at)| OtherDraft {
                person: names.name(&person),
                updated_at,
            })
            .collect(),
    })?;
    with_files(answer, &held, false)
}

pub fn found_pictures(held: &[Attachment], doc: &Value) -> Vec<ShownPicture> {
    let used = document::extract(doc).uploads;
    pictures(held)
        .into_iter()
        .filter(|one| used.iter().any(|blob| one.src.ends_with(blob.as_str())))
        .collect()
}
