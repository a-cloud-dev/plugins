use std::collections::BTreeMap;

use acloud::prelude::*;

const MOST_MERGED: usize = 512 * 1024;
const MOST_WORK: usize = 60_000_000;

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
    Gone,
    Forget,
}

pub fn doing(local: Option<&str>, base: Option<&Base>, far: Option<&str>) -> Doing {
    match (base, far) {
        (None, None) => Doing::Nothing,
        (Some(base), None) if local == Some(base.ours.as_str()) => Doing::Delete,
        (Some(_), None) if local.is_some() => Doing::Gone,
        (Some(_), None) => Doing::Forget,
        (Some(base), Some(far)) if base.theirs == far => Doing::Nothing,
        (Some(base), Some(_)) if local == Some(base.ours.as_str()) => Doing::Take,
        (_, Some(_)) if local.is_none() => Doing::Take,
        (_, Some(_)) => Doing::Both,
    }
}

fn work(before: &str, after: &str) -> usize {
    let same = |pairs: &mut dyn Iterator<Item = (&str, &str)>| {
        pairs.take_while(|(one, other)| one == other).count()
    };
    let start = same(&mut before.lines().zip(after.lines()));
    let (old, new) = (
        before.lines().count() - start,
        after.lines().count() - start,
    );
    let ends = before.lines().rev().zip(after.lines().rev());
    let end = same(&mut ends.take(old.min(new)));
    (old - end + 1).saturating_mul(new - end + 1)
}

pub struct Merging {
    left: usize,
}

impl Merging {
    pub fn start() -> Self {
        Self { left: MOST_WORK }
    }

    pub fn together(&mut self, before: &str, ours: &str, theirs: &str) -> Option<String> {
        let all = [before, ours, theirs];
        if all.iter().any(|text| text.len() > MOST_MERGED) {
            return None;
        }
        let needed = work(before, ours).saturating_add(work(before, theirs));
        self.left = self.left.checked_sub(needed)?;
        diffy::merge(before, ours, theirs).ok()
    }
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
            (Some("x"), base, None, Doing::Gone),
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
        let mut merging = Merging::start();
        let made = merging.together(before, ours, theirs);
        assert_eq!(made.as_deref(), Some(both));
        assert_eq!(merging.together(before, ours, "EINS\n"), None);
    }

    #[test]
    fn texts_without_a_common_line_are_not_put_together() {
        let lines = |step: usize| -> String {
            let all = (0..60_000).map(|one: usize| format!("{}\n", one * step % 9_973));
            all.collect()
        };
        let mut merging = Merging::start();
        assert_eq!(merging.together(&lines(1), &lines(7), &lines(31)), None);
        assert_eq!(merging.left, MOST_WORK);
        let long = lines(1);
        let ours = format!("mine\n{long}");
        let theirs = format!("{long}theirs\n");
        let both = format!("mine\n{long}theirs\n");
        assert_eq!(merging.together(&long, &ours, &theirs), Some(both));
    }

    #[test]
    fn many_texts_share_what_may_be_spent() {
        let lines =
            |sign: &str| -> String { (0..5_000).map(|at| format!("{sign}{at}\n")).collect() };
        let mut merging = Merging::start();
        let (before, ours) = (lines("a"), lines("b"));
        assert!(merging.together(&before, &ours, &before).is_some());
        assert!(merging.together(&before, &ours, &before).is_some());
        assert!(merging.together(&before, &ours, &before).is_none());
    }
}
