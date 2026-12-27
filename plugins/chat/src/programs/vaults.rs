use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::{Desk, Told};
use crate::matrix::house::{Deposit, Place, Vault, Vaults};
use crate::matrix::wire::{Answered, Refusal};

const LARGEST: usize = 65_536;

const LATEST: &str = r#"SELECT v."version", v."algorithm", v."auth", v."etag",
    (SELECT count(*) FROM "deposit" d WHERE d."person" = v."person" AND d."version" = v."version")
    FROM "vault" v WHERE v."person" = $1 AND NOT v."gone" AND ($2::bigint IS NULL OR v."version" = $2)
    ORDER BY v."version" DESC LIMIT 1"#;
const OPEN: &str = r#"INSERT INTO "vault" ("person", "version", "algorithm", "auth", "etag", "gone")
    SELECT $1, coalesce(max("version"), 0) + 1, $2, $3, 0, false FROM "vault" WHERE "person" = $1
    RETURNING "version""#;
const PUT: &str = r#"INSERT INTO "deposit"
    ("person", "version", "room", "session", "first", "forwarded", "verified", "value")
    SELECT $1, $2, d.one->>'room', d.one->>'session', (d.one->>'first')::bigint,
        (d.one->>'forwarded')::bigint, (d.one->>'verified')::boolean, d.one->'data'
        FROM jsonb_array_elements($3::jsonb) AS d(one)
    ON CONFLICT ("person", "version", "room", "session") DO UPDATE SET "first" = excluded."first",
        "forwarded" = excluded."forwarded", "verified" = excluded."verified", "value" = excluded."value"
        WHERE (excluded."verified", -excluded."first", -excluded."forwarded")
            > ("deposit"."verified", -"deposit"."first", -"deposit"."forwarded")"#;
const FOUND: &str = r#"SELECT "room", "session", "first", "forwarded", "verified", "value" FROM "deposit"
    WHERE "person" = $1 AND "version" = $2 AND ($3::text IS NULL OR "room" = $3)
        AND ($4::text IS NULL OR "session" = $4) ORDER BY "room", "session""#;
const WITHDRAW: &str = r#"DELETE FROM "deposit" WHERE "person" = $1 AND "version" = $2
    AND ($3::text IS NULL OR "room" = $3) AND ($4::text IS NULL OR "session" = $4)"#;

type Line = (String, String, i64, i64, bool, Json<Value>);

impl Desk {
    fn turn(&self, version: i64) -> Answered<()> {
        acloud::db::statement(
            r#"UPDATE "vault" SET "etag" = "etag" + 1 WHERE "person" = $1 AND "version" = $2"#,
        )
        .bind(self.caller.id.clone())
        .bind(version)
        .execute()
        .map(drop)
        .told()
    }
}

impl Vaults for Desk {
    fn vault(&self, version: Option<i64>) -> Answered<Option<Vault>> {
        let found: Option<(i64, String, Json<Value>, i64, i64)> = acloud::db::statement(LATEST)
            .bind(self.caller.id.clone())
            .bind(version)
            .one()
            .told()?;
        Ok(found.map(|(version, algorithm, auth, etag, count)| Vault {
            version,
            algorithm,
            auth: auth.0,
            etag,
            count,
        }))
    }

    fn open_vault(&self, algorithm: &str, auth: &Value) -> Answered<i64> {
        if auth.to_string().len() > LARGEST {
            return Err(Refusal::new(413, "M_TOO_LARGE", "This is too large"));
        }
        let made: Option<(i64,)> = acloud::db::statement(OPEN)
            .bind(self.caller.id.clone())
            .bind(algorithm.to_owned())
            .bind(Json(auth.clone()))
            .one()
            .told()?;
        made.map(|(version,)| version)
            .ok_or_else(|| Refusal::missing("Unknown backup version"))
    }

    fn change_vault(&self, version: i64, auth: &Value) -> Answered<()> {
        acloud::db::statement(
            r#"UPDATE "vault" SET "auth" = $3 WHERE "person" = $1 AND "version" = $2"#,
        )
        .bind(self.caller.id.clone())
        .bind(version)
        .bind(Json(auth.clone()))
        .execute()
        .map(drop)
        .told()
    }

    fn drop_vault(&self, version: i64) -> Answered<()> {
        self.withdraw(version, (None, None))?;
        acloud::db::statement(
            r#"UPDATE "vault" SET "gone" = true WHERE "person" = $1 AND "version" = $2"#,
        )
        .bind(self.caller.id.clone())
        .bind(version)
        .execute()
        .map(drop)
        .told()
    }

    fn deposit(&self, version: i64, found: &[Deposit]) -> Answered<()> {
        let rows: Vec<Value> = found
            .iter()
            .map(|one| {
                json!({ "room": one.room, "session": one.session, "first": one.first,
                    "forwarded": one.forwarded, "verified": one.verified, "data": one.data })
            })
            .collect();
        let changed = acloud::db::statement(PUT)
            .bind(self.caller.id.clone())
            .bind(version)
            .bind(Json(rows))
            .execute()
            .told()?;
        if changed == 0 {
            return Ok(());
        }
        self.turn(version)
    }

    fn deposits(&self, version: i64, (room, session): Place<'_>) -> Answered<Vec<Deposit>> {
        let rows: Vec<Line> = acloud::db::statement(FOUND)
            .bind(self.caller.id.clone())
            .bind(version)
            .bind(room.map(str::to_owned))
            .bind(session.map(str::to_owned))
            .rows()
            .told()?;
        let told =
            rows.into_iter().map(
                |(room, session, first, forwarded, verified, data)| Deposit {
                    room,
                    session,
                    first,
                    forwarded,
                    verified,
                    data: data.0,
                },
            );
        Ok(told.collect())
    }

    fn withdraw(&self, version: i64, (room, session): Place<'_>) -> Answered<()> {
        let gone = acloud::db::statement(WITHDRAW)
            .bind(self.caller.id.clone())
            .bind(version)
            .bind(room.map(str::to_owned))
            .bind(session.map(str::to_owned))
            .execute()
            .told()?;
        if gone == 0 {
            return Ok(());
        }
        self.turn(version)
    }
}
