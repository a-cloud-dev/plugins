use acloud::db::statement;
use acloud::prelude::*;

struct Change {
    from: usize,
    old_to: usize,
    new_to: usize,
}

fn change(old: &[u16], new: &[u16]) -> Change {
    let same =
        |pairs: &mut dyn Iterator<Item = (&u16, &u16)>| pairs.take_while(|(a, b)| a == b).count();
    let from = same(&mut old.iter().zip(new));
    let rest = old.len().min(new.len()) - from;
    let tail = same(&mut old.iter().rev().zip(new.iter().rev()).take(rest));
    Change {
        from,
        old_to: old.len() - tail,
        new_to: new.len() - tail,
    }
}

fn nearest(new: &[u16], quote: &[u16], about: usize) -> Option<usize> {
    if quote.is_empty() || quote.len() > new.len() {
        return None;
    }
    let found = new.windows(quote.len()).enumerate();
    let found = found.filter(|(_, part)| *part == quote).map(|(at, _)| at);
    found.min_by_key(|at| at.abs_diff(about))
}

pub fn moved(old: &[u16], new: &[u16], (from, to): (usize, usize)) -> (usize, usize) {
    let (from, to) = (
        from.min(old.len()),
        to.clamp(from.min(old.len()), old.len()),
    );
    let Change {
        from: start,
        old_to,
        new_to,
    } = change(old, new);
    if to <= start {
        return (from, to);
    }
    if from >= old_to {
        return (from - old_to + new_to, to - old_to + new_to);
    }
    let quote = &old[from..to];
    if let Some(at) = nearest(new, quote, from) {
        return (at, at + quote.len());
    }
    let left = if from <= start { from } else { start };
    let right = if to >= old_to {
        to - old_to + new_to
    } else {
        new_to
    };
    (left, right.max(left))
}

fn is_ahead(old: &[u16], new: &[u16], from: usize, quote: &str) -> bool {
    let quote: Vec<u16> = quote.encode_utf16().collect();
    let stands = |text: &[u16]| {
        text.get(from..)
            .is_some_and(|rest| rest.starts_with(&quote))
    };
    !quote.is_empty() && stands(new) && !stands(old)
}

pub fn follow(entry: Id, old: &str, new: &str) -> Result<()> {
    let marks: Vec<(Id, i32, i32, String)> = statement(
        "SELECT id, from_at, to_at, quote FROM remark WHERE entry = $1 AND parent IS NULL",
    )
    .bind(entry)
    .rows()?;
    if marks.is_empty() {
        return Ok(());
    }
    let old: Vec<u16> = old.encode_utf16().collect();
    let new: Vec<u16> = new.encode_utf16().collect();
    for (id, from, to, quote) in marks {
        let before = (usize::try_from(from)?, usize::try_from(to)?);
        if is_ahead(&old, &new, before.0, &quote) {
            continue;
        }
        let after = moved(&old, &new, before);
        if after != before {
            statement("UPDATE remark SET from_at = $2, to_at = $3 WHERE id = $1")
                .bind(id)
                .bind(i32::try_from(after.0)?)
                .bind(i32::try_from(after.1)?)
                .execute()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(old: &str, new: &str, quote: &str) -> String {
        let units = |text: &str| text.encode_utf16().collect::<Vec<u16>>();
        let from = units(&old[..old.find(quote).unwrap_or(0)]).len();
        let new = units(new);
        let (from, to) = moved(&units(old), &new, (from, from + units(quote).len()));
        String::from_utf16_lossy(&new[from..to])
    }

    #[test]
    fn a_mark_moves_with_what_is_written_before_it() {
        assert_eq!(after("one two three", "zero one two three", "two"), "two");
        assert_eq!(after("one two three", "one two three four", "two"), "two");
        assert_eq!(after("🚢 two three", "🚢🚢 two three", "three"), "three");
    }

    #[test]
    fn a_mark_made_in_words_not_yet_saved_stays() {
        let units = |text: &str| text.encode_utf16().collect::<Vec<u16>>();
        let (old, new) = (units("the quay"), units("see the quay"));
        assert!(is_ahead(&old, &new, 8, "quay"));
        assert!(!is_ahead(&old, &new, 4, "quay"));
        assert!(!is_ahead(&old, &new, 8, ""));
    }

    #[test]
    fn a_mark_between_two_changes_is_found_by_its_words() {
        assert_eq!(after("a two b", "aaa two bbb", "two"), "two");
        assert_eq!(after("two a two b", "two aaa two bbb", "a two"), "a two");
    }

    #[test]
    fn a_mark_grows_with_what_is_written_inside() {
        assert_eq!(
            after("see the quay here", "see the old quay here", "the quay"),
            "the old quay"
        );
        assert_eq!(after("see the quay here", "see here", "the quay "), "");
    }
}
