use acloud::db::statement;
use acloud::prelude::*;

use super::{account, is_allowed};
use crate::tables::Connected;

const AT_ONCE: i64 = 50;

pub fn sweep() -> Result<()> {
    statement("DELETE FROM visit WHERE until <= now()").execute()?;
    let noted = match is_allowed()? {
        true => "UPDATE connected SET resting_since = NULL WHERE resting_since IS NOT NULL",
        false => "UPDATE connected SET resting_since = now() WHERE resting_since IS NULL",
    };
    statement(noted).execute()?;
    let over = statement(
        "SELECT id FROM connected WHERE resting_since < now() - interval '30 days'
         OR (state <> 'on' AND made_at < now() - interval '1 day') ORDER BY id LIMIT $1",
    )
    .bind(AT_ONCE)
    .rows::<(i64,)>()?;
    for (id,) in over {
        if let Some(row) = Connected::find(id.into())? {
            account::end(&row)?;
        }
    }
    Ok(())
}
