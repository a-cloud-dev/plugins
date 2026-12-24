use acloud::prelude::*;

use crate::events::undo::Step;
use crate::settings::Settings;

#[derive(Table)]
pub struct Preference {
    pub id: Id,
    #[unique]
    pub person: String,
    pub settings: Json<Settings>,
    pub hidden: Json<Vec<String>>,
}

#[derive(Table)]
#[table(index(person, id))]
pub struct Undo {
    pub id: Id,
    pub person: String,
    pub steps: Json<Vec<Step>>,
    pub mails: Json<Vec<String>>,
}

#[derive(Table)]
pub struct Mailbox {
    pub id: Id,
    #[unique]
    pub person: String,
    pub token: String,
}
