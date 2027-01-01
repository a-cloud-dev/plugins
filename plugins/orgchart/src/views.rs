use acloud::prelude::*;

use crate::access::{self, Part, Reach};
use crate::card::Card;
use crate::charts::Access;
use crate::columns::Columns;
use crate::day;
use crate::filed::InFiles;
use crate::history::Steps;
use crate::import::Preview;
use crate::planned::Ahead;

#[data]
pub struct ChartName {
    pub id: i64,
    pub name: String,
}

#[data]
pub struct Frame {
    pub id: i64,
    pub name: String,
    pub charts: Vec<ChartName>,
    pub is_administrator: bool,
    pub may_edit: bool,
    pub may_share: bool,
    pub part: String,
    pub own: Option<i64>,
    pub today: String,
}

fn names() -> Result<Vec<ChartName>> {
    let all = access::visible()?.into_iter();
    let names = all.map(|chart| ChartName {
        id: chart.id.get(),
        name: chart.name,
    });
    Ok(names.collect())
}

impl Frame {
    pub fn of(reach: &Reach) -> Result<Self> {
        let part = match reach.part {
            Part::All => "all",
            Part::Below { .. } => "below",
            Part::Nothing => "nothing",
        };
        Ok(Self {
            id: reach.chart.id.get(),
            name: reach.chart.name.clone(),
            charts: names()?,
            is_administrator: access::is_administrator()?,
            may_edit: reach.may_edit(),
            may_share: reach.may_share,
            part: part.to_owned(),
            own: reach.own,
            today: day::today(&reach.chart.zone)?,
        })
    }
}

#[acloud::view]
pub struct Start {
    pub is_administrator: bool,
}

#[acloud::view]
pub struct Board {
    pub frame: Frame,
    pub show: String,
    pub at: Option<i64>,
    pub columns: Columns,
    pub card: Option<Card>,
}

#[acloud::view]
pub struct Changes {
    pub frame: Frame,
    pub steps: Steps,
    pub ahead: Vec<Ahead>,
}

#[acloud::view]
pub struct Exchange {
    pub frame: Frame,
    pub preview: Option<Preview>,
}

#[acloud::view]
pub struct Settings {
    pub frame: Frame,
    pub leads_edit: bool,
    pub own_details: bool,
    pub hidden: Vec<String>,
    pub access: Access,
}

#[acloud::view]
pub struct Export {
    pub frame: Frame,
    pub columns: Columns,
    pub from: Option<i64>,
    pub kept: Vec<InFiles>,
    pub made: bool,
}
