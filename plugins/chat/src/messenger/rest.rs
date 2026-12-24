use acloud::prelude::*;

use super::log::{self, Fresh};
use super::tally;
use crate::context::Caller;
use crate::live;

pub fn rest(caller: &Caller, rooms: &[String], shut: bool) -> Result<()> {
    let mut rooms = rooms.to_vec();
    rooms.sort();
    for room in &rooms {
        let mut numbers = tally::reserve(room, 1)?;
        let told = Fresh {
            room: room.clone(),
            person: caller.id.clone(),
            kind: "role",
            ..Fresh::default()
        };
        log::append(&mut numbers, &[told])?;
        live::room_changed(room)?;
    }
    acloud::db::statement(
        r#"UPDATE "conversation" SET "shut" = $2
            WHERE "room" = ANY(ARRAY(SELECT jsonb_array_elements_text($1::jsonb)))"#,
    )
    .bind(Json(rooms))
    .bind(shut)
    .execute()
    .map(drop)
}
