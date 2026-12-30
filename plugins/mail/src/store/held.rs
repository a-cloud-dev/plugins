use acloud::blobs;
use acloud::db::statement;
use acloud::prelude::*;

pub fn release(blob: &str) -> Result<()> {
    let held = statement(
        "SELECT EXISTS (SELECT 1 FROM letter WHERE blob = $1)
             OR EXISTS (SELECT 1 FROM errand WHERE blob = $1)
             OR EXISTS (SELECT 1 FROM posting WHERE blob = $1)",
    )
    .bind(blob.to_owned())
    .one::<(bool,)>()?;
    match held {
        Some((false,)) => blobs::release(blob),
        _ => Ok(()),
    }
}
