use std::time::Duration;

use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;

use crate::tables::{NewReply, Reply};

const KEPT: Duration = Duration::from_secs(3_600);

pub fn keep(blob: &Blob) -> Result<()> {
    blob.keep()?;
    Reply::insert(NewReply {
        blob: blob.id.clone(),
        at: Timestamp::now(),
    })?;
    forget_old()?;
    acloud::db::save()
}

pub fn forget_old() -> Result<()> {
    let old: Vec<(String,)> = statement("DELETE FROM reply WHERE at < $1 RETURNING blob")
        .bind(Timestamp::now().minus(KEPT))
        .rows()?;
    old.iter().try_for_each(|(blob,)| blobs::release(blob))
}
