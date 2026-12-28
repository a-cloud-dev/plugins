use acloud::pages::wants;
use acloud::prelude::*;

pub fn when<T: Default>(property: &str, read: impl FnOnce() -> Result<T>) -> Result<T> {
    if wants(property) {
        read()
    } else {
        Ok(T::default())
    }
}

pub fn wants_tree() -> bool {
    wants("frame") || wants("children")
}
