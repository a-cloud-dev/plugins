use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::blocks::renewed;
use crate::export::{self, Export};
use crate::frame::{self, Frame};
use crate::views::{self, Comparison, ExportFiles, ExportSpace, History, ShownVersion};
use crate::{attachments, diff, drafts, fills, social, versions};

fn compared(access: &Access, page: Id, from: i32, to: i32) -> Result<Comparison> {
    let old = versions::near(page, from)?;
    let new = versions::near(page, to)?;
    let mut lines = diff::compare(
        &[diff::Line::plain(&old.title)],
        &[diff::Line::plain(&new.title)],
    );
    lines.extend(diff::compare(
        &diff::lines(&fills::named(old.doc.0, access.german())?),
        &diff::lines(&fills::named(new.doc.0, access.german())?),
    ));
    Ok(Comparison {
        from: old.number,
        to: new.number,
        lines,
    })
}

pub fn history(
    access: &Access,
    id: Id,
    (number, from, to): (Option<i32>, Option<i32>, Option<i32>),
) -> Result<Answer> {
    let found = access.page(id, Role::View)?;
    let page = found.page;
    let held = attachments::of(id)?;
    let is_chosen = number.is_some() || (from.is_some() && to.is_some());
    let opened = if is_chosen { number } else { page.published };
    let shown = match opened {
        Some(number) => {
            let version = versions::find(id, number)?;
            Some(ShownVersion {
                number,
                title: version.title,
                images: views::found_pictures(&held, &version.doc),
                doc: renewed(version.doc.0),
            })
        }
        None => None,
    };
    let compared = match (from, to) {
        (Some(from), Some(to)) => Some(compared(access, id, from.min(to), from.max(to))?),
        _ => None,
    };
    if compared.as_ref().map(|found| found.to) == page.published && compared.is_some() {
        social::record_visit(id, access.me())?;
    }
    let answer = show(&History {
        frame: Frame::on_page(access, &page)?,
        id,
        title: page.title.clone(),
        role: found.role,
        current: page.published.unwrap_or(0),
        versions: versions::list(id)?,
        discarded: drafts::discarded(id, drafts::thrown_by(id, access.me())?)?,
        chosen: is_chosen,
        shown,
        compared,
    })?;
    views::with_files(answer, &held, false)
}

fn answer(
    frame: Frame,
    title: String,
    back: String,
    made: &Export,
    (part, parts): (i64, i64),
    above: Option<Id>,
) -> Result<Answer> {
    let answer = show(&ExportFiles {
        frame,
        above,
        title,
        back,
        pages: i64::try_from(made.pages)?,
        part,
        parts,
        markdown: "markdown".to_owned(),
        html: "html".to_owned(),
        word: "word".to_owned(),
    })?;
    Ok(answer
        .file("markdown", &made.markdown, Presentation::Download)
        .file("html", &made.html, Presentation::Download)
        .file("word", &made.word, Presentation::Download))
}

pub fn page_export(id: Id) -> Result<Answer> {
    let access = Access::load()?;
    let page = access.page(id, Role::View)?.page;
    let made = export::page(&access, &page)?;
    let frame = Frame::on_page(&access, &page)?;
    let has_children = !crate::tree::children(&access, page.space, Some(id))?.is_empty();
    let above = has_children.then_some(id);
    answer(
        frame,
        page.title,
        format!("/pages/{id}"),
        &made,
        (1, 1),
        above,
    )
}

pub fn space_export(key: &str) -> Result<Answer> {
    let access = Access::load()?;
    let space = frame::by_key(&access, key)?;
    show(&ExportSpace {
        recent: crate::transfer::shown::recent(&access, space.id)?,
        frame: Frame::in_space(&access, &space)?,
    })
}

pub fn space_files(key: &str, part: i64) -> Result<Answer> {
    let access = Access::load()?;
    let space = frame::by_key(&access, key)?;
    let part = part.clamp(1, 1000);
    let (made, parts) = export::space(&access, &space, part)?;
    let frame = Frame::in_space(&access, &space)?;
    answer(
        frame,
        space.name,
        format!("/spaces/{key}"),
        &made,
        (part, parts),
        None,
    )
}
