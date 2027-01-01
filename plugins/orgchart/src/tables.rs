use acloud::prelude::*;

use crate::later::Later;
use crate::state::Look;

#[acloud::resource("view", "edit", "share")]
#[derive(Table)]
pub struct Chart {
    pub id: Id,
    pub name: String,
    #[person(stays)]
    pub owner: String,
    pub zone: String,
    pub leads_edit: bool,
    pub own_details: bool,
    pub hidden: Json<Vec<String>>,
    pub named_on: String,
    pub made_at: Timestamp,
}

#[derive(Table)]
#[table(index(chart, gone, id), index(chart, lead))]
pub struct Seat {
    pub id: Id,
    #[references(Chart, on_delete = cascade)]
    pub chart: Id,
    pub lead: Option<Id>,
    pub second: Option<Id>,
    pub deputy: Option<Id>,
    pub title: String,
    pub department: String,
    pub place: String,
    pub roles: Json<Vec<String>>,
    pub gone: bool,
}

#[derive(Table)]
#[table(unique(chart, person), index(chart, seat))]
pub struct Holder {
    pub id: Id,
    #[references(Chart, on_delete = cascade)]
    pub chart: Id,
    #[references(Seat, on_delete = cascade)]
    #[index]
    pub seat: Id,
    #[person(goes)]
    #[index]
    pub person: Option<String>,
    pub rank: i32,
    pub name: String,
    pub address: String,
    pub phone: String,
    pub place: String,
    pub since: String,
}

#[derive(Table)]
#[table(unique(chart, person))]
pub struct Profile {
    pub id: Id,
    #[references(Chart, on_delete = cascade)]
    pub chart: Id,
    #[person(goes)]
    #[index]
    pub person: String,
    pub title: String,
    pub department: String,
}

#[derive(Table)]
#[table(index(chart, id), index(chart, step), index(seat, id))]
pub struct Change {
    pub id: Id,
    #[references(Chart, on_delete = cascade)]
    pub chart: Id,
    pub seat: Id,
    pub step: String,
    pub action: String,
    #[person(stays)]
    pub by: String,
    pub by_name: String,
    pub at: Timestamp,
    pub before: Option<Json<Look>>,
    pub after: Json<Look>,
    pub undone: bool,
}

#[derive(Table)]
#[table(index(chart, day))]
pub struct Planned {
    pub id: Id,
    #[references(Chart, on_delete = cascade)]
    pub chart: Id,
    pub day: String,
    pub seat: Option<Id>,
    pub patch: Json<Later>,
    #[person(stays)]
    pub by: String,
    pub by_name: String,
    pub made_at: Timestamp,
    pub problem: String,
}

#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct Joined {
    pub line: i32,
    pub seat: i64,
}

#[derive(Table)]
#[table(index(chart, person))]
pub struct Import {
    pub id: Id,
    #[references(Chart, on_delete = cascade)]
    pub chart: Id,
    #[person(goes)]
    pub person: String,
    pub name: String,
    pub blob: String,
    pub step: String,
    pub taken: i64,
    pub joined: Json<Vec<Joined>>,
    #[index]
    pub made_at: Timestamp,
}

#[derive(Table)]
#[table(unique(chart, person, kind))]
pub struct Filed {
    pub id: Id,
    #[references(Chart, on_delete = cascade)]
    pub chart: Id,
    #[person(goes)]
    pub person: String,
    pub kind: String,
    pub folder: String,
    pub file: String,
    pub name: String,
}

#[derive(Table)]
pub struct Offered {
    pub id: Id,
    #[index]
    #[references(Chart, on_delete = cascade)]
    pub chart: Id,
    #[index]
    #[person(goes)]
    pub person: String,
    pub blob: String,
    #[index]
    pub made_at: Timestamp,
}
