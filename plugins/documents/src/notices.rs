use acloud::prelude::*;

use crate::{due, rules};

pub fn is_waiting() -> Result<bool> {
    Ok(rules::is_waiting()? || due::is_waiting()?)
}

pub fn tell_some() -> Result<bool> {
    Ok(rules::tell_some()? || due::tell_some()?)
}
