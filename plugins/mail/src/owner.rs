use acloud::prelude::*;

use crate::connected;
use crate::inherited;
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
        let id = match inherited::open_to(&me, &self.r#box)? {
            Some(owner) => owner,
            None => {
                let id = self.r#box.parse().map_err(|_| Error::not_found())?;
                connected::open_to(&me, id)?
            }
        };
        let _before = mailbox::set_owner(Some(id.clone()));
        Ok(Owner { id, _before })
    }
}
