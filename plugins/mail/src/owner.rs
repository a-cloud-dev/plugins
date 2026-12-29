use acloud::prelude::*;

use crate::connected;
use crate::mailbox::{self, Before};

#[data]
pub struct Whose {
    #[serde(default)]
    r#box: String,
}

pub struct Owner {
    pub id: String,
    _before: Before,
}

impl Whose {
    pub fn owner(&self) -> Result<Owner> {
        let me = me()?.id;
        if self.r#box.is_empty() {
            let _before = mailbox::set_owner(None);
            return Ok(Owner { id: me, _before });
        }
        let id = connected::owner(self.r#box.parse().map_err(|_| Error::not_found())?);
        let found = connected::of(&id)?.filter(|row| row.person == me);
        found.ok_or_else(Error::not_found)?;
        let _before = mailbox::set_owner(Some(id.clone()));
        Ok(Owner { id, _before })
    }
}
