use std::collections::BTreeMap;

use gridcraft_engine::model::Comment;
use office_bridge::together::weave::merged;

type Remarks = BTreeMap<String, Comment>;

fn answered(mut first: Comment, second: &Comment) -> Comment {
    let is_dated = first.dates.len() == first.replies.len() + 1;
    first
        .replies
        .push((second.author.clone(), second.text.clone()));
    first.replies.extend(second.replies.iter().cloned());
    if is_dated && second.dates.len() == second.replies.len() + 1 {
        first.dates.extend(second.dates.iter().cloned());
    }
    first.preserved_note_text = None;
    first
}

fn both(theirs: &Comment, mine: &Comment) -> Comment {
    if theirs.threaded {
        return answered(theirs.clone(), mine);
    }
    if mine.threaded {
        return answered(mine.clone(), theirs);
    }
    with_text(theirs, format!("{}\n{}", theirs.text, mine.text))
}

fn with_text(held: &Comment, text: String) -> Comment {
    Comment {
        text,
        preserved_note_text: None,
        ..held.clone()
    }
}

fn worded(texts: [&str; 3]) -> String {
    let words = texts.map(|text| {
        text.split_inclusive(char::is_whitespace)
            .collect::<Vec<_>>()
    });
    let mut is_apart = false;
    let woven = merged(
        [&words[0], &words[1], &words[2]],
        |a, b| a.trim_end() == b.trim_end(),
        |_, theirs, _| {
            is_apart = true;
            theirs.to_vec()
        },
    );
    if is_apart {
        return format!("{}\n{}", texts[1], texts[2]);
    }
    woven.concat()
}

pub fn of_both([base, mut theirs, mut mine]: [Remarks; 3]) -> [Remarks; 3] {
    for (cell, own) in &mut mine {
        let Some(other) = theirs.get_mut(cell) else {
            continue;
        };
        let is_alike = other.threaded == own.threaded;
        match base.get(cell) {
            Some(was) if was.threaded || *was == *other || *was == *own => {}
            Some(was) if is_alike => {
                let text = worded([&was.text, &other.text, &own.text]);
                *other = with_text(other, text.clone());
                *own = with_text(own, text);
            }
            None if is_alike && other.text == own.text && other.author == own.author => {}
            _ => {
                let one = both(other, own);
                (*other, *own) = (one.clone(), one);
            }
        }
    }
    [base, theirs, mine]
}
