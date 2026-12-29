use std::collections::BTreeMap;

use acloud::prelude::*;
use acloud::serde_json::Value;

use super::Desk;
use super::keeping::{Counter, bump};
use crate::context::caller;
use crate::matrix;

pub fn news(device: &str, server: &str, since: (i64, &BTreeMap<String, i64>)) -> Result<Value> {
    let desk = Desk {
        caller: caller()?,
        device: device.to_owned(),
        server: server.to_owned(),
        address: String::new(),
    };
    matrix::news(&desk, since).map_err(|refusal| Error::internal(refusal.message))
}

pub fn drop_device(person: &str, device: &str) -> Result<()> {
    for dropped in [
        r#"DELETE FROM "lock" WHERE "person" = $1 AND "device" = $2"#,
        r#"DELETE FROM "spare" WHERE "person" = $1 AND "device" = $2"#,
        r#"DELETE FROM "posted" WHERE "person" = $1 AND "device" = $2"#,
        r#"DELETE FROM "claimed" WHERE "person" = $1 AND "device" = $2"#,
        r#"DELETE FROM "waypoint" WHERE "person" = $1 AND "device" = $2"#,
        r#"DELETE FROM "signed" WHERE "person" = $1 AND "target" = $2"#,
    ] {
        acloud::db::statement(dropped)
            .bind(person.to_owned())
            .bind(device.to_owned())
            .execute()?;
    }
    bump(&[person.to_owned()], Counter::Ring)
}

pub fn drop_identity<const N: usize>(person: &str, secrets: [&str; N]) -> Result<()> {
    for dropped in [
        r#"DELETE FROM "signet" WHERE "person" = $1"#,
        r#"DELETE FROM "signed" WHERE "person" = $1 OR "signer" = $1"#,
        r#"DELETE FROM "deposit" WHERE "person" = $1"#,
        r#"UPDATE "vault" SET "gone" = true WHERE "person" = $1"#,
    ] {
        acloud::db::statement(dropped)
            .bind(person.to_owned())
            .execute()?;
    }
    acloud::db::statement(
        r#"DELETE FROM "keepsake" USING jsonb_array_elements_text($2::jsonb) AS s(start)
            WHERE "keepsake"."person" = $1 AND left("keepsake"."kind", length(s.start)) = s.start"#,
    )
    .bind(person.to_owned())
    .bind(Json(secrets.map(str::to_owned).to_vec()))
    .execute()?;
    bump(&[person.to_owned()], Counter::Ring)
}
