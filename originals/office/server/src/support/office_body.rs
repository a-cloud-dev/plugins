use crate::http::{Failure, Result};

pub fn require_revision(revision: &str) -> Result<()> {
    if revision.is_empty() || revision.len() > 200 {
        return Err(Failure::invalid("revision", "required"));
    }
    Ok(())
}
