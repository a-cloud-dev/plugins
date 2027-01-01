use acloud::prelude::*;

use crate::tables::{Form, Sheet};

pub struct Visitor {
    pub person: String,
}

pub fn visitor(form: Id) -> Result<(Visitor, Form)> {
    if !Sheet::item(form).can("fill")? {
        return Err(Error::not_found());
    }
    let held = Form::get(form)?;
    if held.deleted_at.is_some() || held.state == "draft" {
        return Err(Error::not_found());
    }
    let person = me()?.id;
    Ok((Visitor { person }, held))
}
