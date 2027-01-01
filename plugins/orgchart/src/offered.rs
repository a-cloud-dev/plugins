use std::time::Duration;

use acloud::blobs::{self, Blob};
use acloud::db::Select;
use acloud::prelude::*;

use crate::access::Reach;
use crate::tables::{NewOffered, Offered};

const KEPT: Duration = Duration::from_hours(2);

pub fn keep(reach: &Reach, blob: &Blob) -> Result<()> {
    drop_of(&reach.me.id)?;
    blob.keep()?;
    Offered::insert(NewOffered {
        chart: reach.chart.id,
        person: reach.me.id.clone(),
        blob: blob.id.clone(),
        made_at: Timestamp::now(),
    })?;
    Ok(())
}

fn drop_where(wanted: impl Fn() -> Select<Offered>) -> Result<()> {
    loop {
        let rows = wanted().order_by("id").page(Page::default()).all()?;
        if rows.is_empty() {
            return Ok(());
        }
        for row in rows {
            Offered::delete(row.id)?;
            blobs::release(&row.blob)?;
        }
    }
}

pub fn sweep() -> Result<()> {
    let old = Timestamp::now().minus(KEPT);
    drop_where(|| Offered::query().filter(Offered::MADE_AT.lt(old)))
}

pub fn drop_all(chart: Id) -> Result<()> {
    drop_where(|| Offered::query().filter(Offered::CHART.eq(chart)))
}

pub fn drop_of(person: &str) -> Result<()> {
    drop_where(|| Offered::query().filter(Offered::PERSON.eq(person.to_owned())))
}
