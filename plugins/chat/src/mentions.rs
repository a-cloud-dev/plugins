use std::collections::BTreeSet;

use acloud::prelude::*;

use crate::messenger::Member;
use crate::tags;
use crate::writing::Words;

const MOST_CALLED: usize = 1000;

pub const EVERYBODY: [&str; 4] = ["channel", "here", "everyone", "team"];

#[derive(Default)]
pub struct Called {
    pub people: Vec<String>,
    pub by_name: Vec<String>,
    pub everybody: bool,
}

fn is_word(letter: Option<char>) -> bool {
    letter.is_some_and(char::is_alphanumeric)
}

fn names_in<'n>(text: &str, known: &BTreeSet<&'n str>) -> BTreeSet<&'n str> {
    text.match_indices('@')
        .filter(|(at, _)| !is_word(text[..*at].chars().next_back()))
        .filter_map(|(at, _)| {
            let rest = &text[at + 1..];
            known
                .iter()
                .copied()
                .filter(|name| !name.is_empty())
                .filter(|name| {
                    rest.strip_prefix(name)
                        .is_some_and(|after| !is_word(after.chars().next()))
                })
                .max_by_key(|name| name.len())
        })
        .collect()
}

pub fn called(room: &str, words: &Words, members: &[Member]) -> Result<Called> {
    let Words { text, mentions, .. } = words;
    if !text.contains('@') && mentions.is_empty() {
        return Ok(Called::default());
    }
    let tags = tags::called(room)?;
    let inside = || members.iter().filter(|member| member.is_inside());
    let known = EVERYBODY
        .into_iter()
        .chain(inside().map(|member| member.name.as_str()))
        .chain(tags.iter().map(|(name, _)| name.as_str()))
        .collect();
    let named = names_in(text, &known);
    let everybody = EVERYBODY.iter().any(|word| named.contains(word));
    let tagged: BTreeSet<&String> = tags
        .iter()
        .filter(|(name, _)| named.contains(name.as_str()))
        .flat_map(|(_, people)| &people.0)
        .collect();
    let is_named = |member: &&Member| named.contains(member.name.as_str());
    let who = |found: &mut dyn Iterator<Item = &Member>| {
        found
            .map(|member| member.person.clone())
            .take(MOST_CALLED)
            .collect()
    };
    Ok(Called {
        people: who(&mut inside().filter(|member| {
            everybody
                || is_named(member)
                || tagged.contains(&member.person)
                || mentions.contains(&member.person)
        })),
        by_name: who(&mut inside().filter(is_named)),
        everybody,
    })
}
