use std::collections::BTreeMap;

use acloud::prelude::*;

const MOST_MERGED: usize = 512 * 1024;
const MOST_WORK: usize = 600_000;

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

fn steps(before: &str, after: &str, most: usize) -> Option<usize> {
    let mut old: Vec<&str> = before.lines().collect();
    let mut new: Vec<&str> = after.lines().collect();
    while old.last().is_some_and(|line| new.last() == Some(line)) {
        old.pop();
        new.pop();
    }
    let start = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let (old, new) = (&old[start..], &new[start..]);
    let middle = most.isqrt() * 2 + 2;
    let mut reached = vec![0_usize; middle * 2];
    let mut spent = 0;
    for far in 0..=old.len() + new.len() {
        spent += far + 1;
        if spent > most {
            return None;
        }
        for at in (middle - far..=middle + far).step_by(2) {
            let is_down =
                at == middle - far || (at != middle + far && reached[at - 1] < reached[at + 1]);
            let mut x = if far == 0 {
                0
            } else if is_down {
                reached[at + 1]
            } else {
                reached[at - 1] + 1
            };
            while old
                .get(x)
                .is_some_and(|line| new.get(x + middle - at) == Some(line))
            {
                x += 1;
                spent += 1;
            }
            reached[at] = x;
            if x >= old.len() && x + middle - at >= new.len() {
                return Some(spent);
            }
        }
    }
    None
}

pub struct Merging {
    left: usize,
}

impl Merging {
    pub fn start() -> Self {
        Self { left: MOST_WORK }
    }

    pub fn spend(&mut self, work: usize) -> bool {
        let left = self.left.checked_sub(work);
        self.left = left.unwrap_or(self.left);
        left.is_some()
    }

    pub fn together(&mut self, before: &str, ours: &str, theirs: &str) -> Option<String> {
        let all = [before, ours, theirs];
        if all.iter().any(|text| text.len() > MOST_MERGED) {
            return None;
        }
        for after in [ours, theirs] {
            let needed = steps(before, after, self.left);
            self.left -= needed.unwrap_or(self.left);
            needed?;
        }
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
        let mut merging = Merging::start();
        let long = lines(1);
        let ours = format!("mine\n{long}");
        let theirs = format!("{long}theirs\n");
        let both = format!("mine\n{long}theirs\n");
        assert_eq!(merging.together(&long, &ours, &theirs), Some(both));
    }

    #[test]
    fn many_texts_share_what_may_be_spent() {
        let lines = |sign: &str| -> String {
            let all = (0..350).map(|at| format!("{sign}{at}\n"));
            all.collect()
        };
        let mut merging = Merging::start();
        let (before, ours) = (lines("a"), lines("b"));
        assert!(merging.together(&before, &ours, &before).is_some());
        assert!(merging.together(&before, &ours, &before).is_some());
        assert!(merging.together(&before, &ours, &before).is_none());
    }
}
