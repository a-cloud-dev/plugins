use acloud::prelude::*;

use super::{allowed, bases, changed, locals};
use crate::access::Held;
use crate::entries::Item;
use crate::history;

const MOST_SHOWN: usize = 9_000;
const AROUND: usize = 2;
const BEFORE: usize = 200;

#[data]
pub struct Inside {
    pub is_text: bool,
    pub before: String,
    pub after: String,
    pub is_cut: bool,
}

fn cut(text: &str) -> (String, bool) {
    let found: String = text.chars().take(MOST_SHOWN).collect();
    let is_cut = found.len() < text.len();
    (found, is_cut)
}

fn near(before: &str, after: &str) -> ((String, bool), (String, bool)) {
    let same = before.chars().zip(after.chars());
    let same = same.take_while(|(a, b)| a == b).count();
    if same < MOST_SHOWN / 2 {
        return (cut(before), cut(after));
    }
    let from = |text: &str| {
        let rest: String = text.chars().skip(same - BEFORE).collect();
        cut(&format!("… {rest}"))
    };
    (from(before), from(after))
}

fn narrowed(before: &str, after: &str) -> Inside {
    let old: Vec<&str> = before.split_inclusive('\n').collect();
    let new: Vec<&str> = after.split_inclusive('\n').collect();
    let shorter = old.len().min(new.len());
    let start = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let same = old.iter().rev().zip(new.iter().rev());
    let end = same.take_while(|(a, b)| a == b).count();
    let end = end.min(shorter - start).saturating_sub(AROUND);
    let start = start.saturating_sub(AROUND);
    let middle = |lines: &[&str]| lines[start..lines.len() - end].concat();
    let ((before, is_before_cut), (after, is_after_cut)) = near(&middle(&old), &middle(&new));
    Inside {
        is_text: true,
        before,
        after,
        is_cut: is_before_cut || is_after_cut,
    }
}

pub fn inside(held: &Held, path: &str) -> Result<Inside> {
    allowed()?;
    let project = held.project.id;
    let (locals, bases) = (locals(project)?, bases(project)?);
    if !changed(&locals, &bases).iter().any(|one| one.path == path) {
        return Err(Error::not_found());
    }
    let item: Option<&Item> = locals.get(path).map(|local| &local.item);
    let base = bases.get(path);
    let content = base.and_then(|base| base.content);
    let is_text = item.is_none_or(|item| item.kind == "text")
        && base.is_none_or(|base| base.content.is_some());
    if !is_text {
        return Ok(Inside {
            is_text,
            before: String::new(),
            after: String::new(),
            is_cut: false,
        });
    }
    let before = content.map(|id| history::body(project, id)).transpose()?;
    let after = item.map(Item::body).transpose()?;
    Ok(narrowed(
        &before.unwrap_or_default(),
        &after.unwrap_or_default(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_changed_is_shown_with_a_little_around_it() {
        let found = narrowed("1\n2\n3\n4\n5\n6\n7\n8\n", "1\n2\n3\n4\nx\n6\n7\n8\n");
        assert_eq!(
            (&*found.before, &*found.after),
            ("3\n4\n5\n6\n7\n", "3\n4\nx\n6\n7\n")
        );
        let found = narrowed("a\na\n", "a\na\na\n");
        assert_eq!((&*found.before, &*found.after), ("a\na\n", "a\na\na\n"));
        let long = "é ".repeat(9_000);
        let found = narrowed(&format!("{long}old"), &format!("{long}new"));
        assert!(found.before.starts_with("… ") && found.before.ends_with("é old"));
        assert!(found.after.ends_with("é new") && found.after.chars().count() == 205);
        let found = narrowed("", &"é\n".repeat(9_000));
        assert!(found.is_cut && found.after.chars().count() == MOST_SHOWN);
    }
}
