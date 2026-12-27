use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;

use acloud::Result;

type Kept = HashMap<String, Box<dyn Any>>;

thread_local! {
    static KEPT: RefCell<Option<Kept>> = const { RefCell::new(None) };
}

struct Ends;

impl Drop for Ends {
    fn drop(&mut self) {
        KEPT.set(None);
    }
}

pub fn during<T>(work: impl FnOnce() -> T) -> T {
    KEPT.set(Some(HashMap::new()));
    let _ends = Ends;
    work()
}

pub fn forget() {
    KEPT.with_borrow_mut(|kept| {
        if let Some(kept) = kept {
            kept.clear();
        }
    });
}

pub fn active() -> bool {
    KEPT.with_borrow(Option::is_some)
}

pub fn get<T: Clone + 'static>(key: &str) -> Option<T> {
    KEPT.with_borrow(|kept| kept.as_ref()?.get(key)?.downcast_ref::<T>().cloned())
}

pub fn put<T: 'static>(key: String, value: T) {
    KEPT.with_borrow_mut(|kept| {
        if let Some(kept) = kept {
            kept.insert(key, Box::new(value));
        }
    });
}

pub fn of<T: Clone + 'static>(key: String, make: impl FnOnce() -> Result<T>) -> Result<T> {
    if let Some(found) = get(&key) {
        return Ok(found);
    }
    let made = make()?;
    if active() {
        put(key, made.clone());
    }
    Ok(made)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_made_once_and_only_while_a_page_is_shown() {
        let count = RefCell::new(0);
        let make = || {
            *count.borrow_mut() += 1;
            Ok(*count.borrow())
        };
        during(|| {
            assert!(matches!(of("a".to_owned(), make), Ok(1)));
            assert!(matches!(of("a".to_owned(), make), Ok(1)));
        });
        assert!(!active());
        assert!(matches!(of("a".to_owned(), make), Ok(2)));
        assert!(matches!(of("a".to_owned(), make), Ok(3)));
    }
}
