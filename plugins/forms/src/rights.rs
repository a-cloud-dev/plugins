use acloud::prelude::*;

use crate::tables::{Form, Results, Sheet};

pub struct Mine {
    pub edit: bool,
    pub share: bool,
    pub answers: bool,
}

pub struct Held {
    pub form: Form,
    pub mine: Mine,
}

fn mine(id: Id) -> Result<Option<Mine>> {
    let actions = Form::item(id).my_actions()?;
    if !actions.iter().any(|action| action == "view") {
        return Ok(None);
    }
    Ok(Some(Mine {
        edit: actions.iter().any(|action| action == "edit"),
        share: actions.iter().any(|action| action == "share"),
        answers: Results::item(id).can("view")?,
    }))
}

pub fn held(id: Id) -> Result<Held> {
    let Some(mine) = mine(id)? else {
        return Err(Error::not_found());
    };
    let form = Form::get(id)?;
    if form.deleted_at.is_some() {
        return Err(Error::not_found());
    }
    Ok(Held { form, mine })
}

fn allowed(held: Held, is_allowed: impl Fn(&Mine) -> bool) -> Result<Held> {
    if is_allowed(&held.mine) {
        Ok(held)
    } else {
        Err(Error::denied())
    }
}

pub fn to_edit(id: Id) -> Result<Held> {
    allowed(held(id)?, |mine| mine.edit)
}

pub fn register(id: Id) -> Result<()> {
    Form::item(id).register()?;
    Results::item(id).register()?;
    Sheet::item(id).register()
}

pub fn unregister(id: Id) -> Result<()> {
    Form::item(id).unregister()?;
    Results::item(id).unregister()?;
    Sheet::item(id).unregister()
}

pub fn owned(id: Id) -> Result<Form> {
    if mine(id)?.is_none() {
        return Err(Error::not_found());
    }
    let form = Form::get(id)?;
    if form.owner == me()?.id {
        Ok(form)
    } else {
        Err(Error::denied())
    }
}
