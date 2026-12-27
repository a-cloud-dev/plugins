use acloud::prelude::*;

use crate::access::Access;
use crate::frame::Frame;
use crate::home::{self, Recent, shown};

const AT_FIRST: usize = 50;
const AT_LAST: usize = 2000;

#[data]
pub struct MineInput {
    #[serde(default)]
    pub show: String,
    #[serde(default)]
    pub most: String,
}

#[acloud::view]
pub struct Mine {
    pub frame: Frame,
    pub show: String,
    pub pages: Vec<Recent>,
    pub more: bool,
}

pub fn screen(access: &Access, asked: &MineInput) -> Result<Mine> {
    let most = asked.most.parse().unwrap_or(AT_FIRST);
    let most = most.clamp(AT_FIRST, AT_LAST);
    let limit = i64::try_from(most + 1)?;
    let (show, mut pages) = match asked.show.as_str() {
        "drafts" => ("drafts", home::drafts(access, limit)?),
        "starred" => ("starred", home::starred(access, limit)?),
        "created" => ("created", created(access, limit)?),
        _ => ("visited", home::visited(access, limit)?),
    };
    let more = pages.len() > most && most < AT_LAST;
    pages.truncate(most);
    Ok(Mine {
        frame: Frame::plain(access)?,
        show: show.to_owned(),
        pages,
        more,
    })
}

fn created(access: &Access, limit: i64) -> Result<Vec<Recent>> {
    let rows = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, s.name, s.id, p.edited_at, p.editor
             FROM wiki_page p JOIN space s ON s.id = p.space
             WHERE p.owner = $1 AND p.state = 'current' AND p.published IS NOT NULL
               AND p.id IS DISTINCT FROM s.home_page AND ",
            crate::may_see!(),
            " ORDER BY p.edited_at DESC, p.id DESC LIMIT $5"
        ))
        .bind(limit)
        .rows()?;
    shown(rows)
}
