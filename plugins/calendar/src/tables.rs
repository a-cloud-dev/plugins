use acloud::prelude::*;

use crate::events::undo::Step;
use crate::settings::Settings;
use crate::transfer::State;

#[derive(Table)]
pub struct Preference {
    pub id: Id,
    #[person(goes)]
    #[unique]
    pub person: String,
    pub settings: Json<Settings>,
    pub hidden: Json<Vec<String>>,
}

#[derive(Table)]
#[table(index(person, id))]
pub struct Undo {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub steps: Json<Vec<Step>>,
    pub mails: Json<Vec<String>>,
}

#[derive(Table)]
#[table(unique(person, address))]
pub struct Invited {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub address: String,
    pub name: String,
    pub at: i64,
}

#[derive(Table)]
pub struct Export {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    #[index]
    pub at: i64,
    pub state: Json<State>,
}

#[derive(Table)]
pub struct Reached {
    pub id: Id,
    #[person(goes)]
    #[unique]
    pub person: String,
    pub addresses: Json<Vec<String>>,
}

#[derive(Table)]
pub struct Signer {
    pub id: Id,
    #[person(goes)]
    #[unique]
    pub person: String,
    pub key: String,
}

#[derive(Table)]
#[table(unique(person, uid))]
pub struct Trusted {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub uid: String,
    pub proof: String,
    #[person(stays)]
    pub sender: String,
}

#[derive(Table)]
#[table(unique(person, calendar))]
pub struct Colour {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    #[references(Calendar, on_delete = cascade)]
    pub calendar: Id,
    pub color: String,
}
