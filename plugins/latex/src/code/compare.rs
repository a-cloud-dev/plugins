use std::collections::BTreeMap;

use acloud::prelude::*;

const MOST_MERGED: usize = 512 * 1024;

pub struct Base {
    pub theirs: String,
    pub ours: String,
    pub content: Option<Id>,
}

pub type Bases = BTreeMap<String, Base>;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Doing {
    Nothing,
    Take,
    Both,
    Delete,
    Forget,
}

pub fn doing(local: Option<&str>, base: Option<&Base>, far: Option<&str>) -> Doing {
    match (base, far) {
        (None, None) => Doing::Nothing,
        (Some(base), None) if local == Some(base.ours.as_str()) => Doing::Delete,
        (Some(_), None) => Doing::Forget,
        (Some(base), Some(far)) if base.theirs == far => Doing::Nothing,
        (Some(base), Some(_)) if local == Some(base.ours.as_str()) => Doing::Take,
        (_, Some(_)) if local.is_none() => Doing::Take,
        (_, Some(_)) => Doing::Both,
    }
}

pub fn together(before: &str, ours: &str, theirs: &str) -> Option<String> {
    let is_small = [before, ours, theirs]
        .iter()
        .all(|text| text.len() <= MOST_MERGED);
    if !is_small {
        return None;
    }
    diffy::merge(before, ours, theirs).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_happens_to_a_file_follows_from_three_versions() {
        let base = Base {
            theirs: "t".to_owned(),
            ours: "o".to_owned(),
            content: None,
        };
        let base = Some(&base);
        for (local, before, far, wanted) in [
            (Some("o"), base, Some("t"), Doing::Nothing),
            (Some("x"), base, Some("t"), Doing::Nothing),
            (None, base, Some("t"), Doing::Nothing),
            (Some("o"), base, Some("n"), Doing::Take),
            (None, base, Some("n"), Doing::Take),
            (Some("x"), base, Some("n"), Doing::Both),
            (Some("o"), base, None, Doing::Delete),
            (Some("x"), base, None, Doing::Forget),
            (None, base, None, Doing::Forget),
            (None, None, Some("n"), Doing::Take),
            (Some("x"), None, Some("n"), Doing::Both),
            (Some("x"), None, None, Doing::Nothing),
        ] {
            assert_eq!(doing(local, before, far), wanted, "{local:?} {far:?}");
        }
    }

    #[test]
    fn changes_in_different_places_go_together() {
        let before = "one\ntwo\nthree\nfour\nfive\n";
        let ours = "ONE\ntwo\nthree\nfour\nfive\n";
        let theirs = "one\ntwo\nthree\nfour\nFIVE\n";
        let both = "ONE\ntwo\nthree\nfour\nFIVE\n";
        assert_eq!(together(before, ours, theirs).as_deref(), Some(both));
        assert_eq!(together(before, ours, "EINS\n"), None);
    }
}
