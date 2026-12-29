use acloud::prelude::*;

use crate::access::Access;
use crate::frame::Frame;
use crate::home::{self, Recent, Row, shown};
use crate::part::{Part, Turn};

const ROWS: i64 = 50;

type Listing = fn(&Access, Turn) -> Result<Vec<Row>>;

#[data]
pub struct MineInput {
    #[serde(default)]
    pub show: String,
    #[serde(default)]
    pub page: String,
}

#[acloud::view]
pub struct Mine {
    pub frame: Frame,
    pub show: String,
    pub pages: Vec<Recent>,
    pub part: Option<Part>,
}

pub fn screen(access: &Access, asked: &MineInput) -> Result<Mine> {
    let (show, list): (_, Listing) = match asked.show.as_str() {
        "drafts" => ("drafts", home::drafts),
        "starred" => ("starred", home::starred),
        "created" => ("created", created),
        _ => ("visited", home::visited),
    };
    let (rows, turn) = Turn::to(&asked.page, ROWS).read(|turn| list(access, turn))?;
    let part = turn.part(rows.len(), rows.first().map_or(0, |row| row.7));
    Ok(Mine {
        frame: Frame::plain(access)?,
        show: show.to_owned(),
        pages: shown(rows)?,
        part,
    })
}

fn created(access: &Access, turn: Turn) -> Result<Vec<Row>> {
    access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, s.name, s.id, p.edited_at, p.editor, count(*) OVER ()
             FROM wiki_page p JOIN space s ON s.id = p.space
             WHERE p.owner = $1 AND p.state = 'current' AND p.published IS NOT NULL
               AND p.id IS DISTINCT FROM s.home_page AND ",
            crate::may_see!(),
            " ORDER BY p.edited_at DESC, p.id DESC LIMIT $5 OFFSET $6"
        ))
        .bind(turn.size)
        .bind(turn.skip())
        .rows()
}
