use super::super::weave::{merged, stretches};
use super::*;

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % sides as u64).unwrap_or(0)
    }

    fn text(&mut self, length: usize) -> Vec<char> {
        (0..length)
            .map(|_| ['a', 'b', 'c', 'd'][self.roll(4)])
            .collect()
    }

    fn edited(&mut self, text: &[char], times: usize) -> Vec<char> {
        let mut text = text.to_vec();
        for _ in 0..times {
            let at = self.roll(text.len() + 1);
            if self.roll(2) == 0 && at < text.len() {
                text.remove(at);
            } else {
                text.insert(at, ['x', 'y', 'z'][self.roll(3)]);
            }
        }
        text
    }
}

fn applied(old: &[char], new: &[char], cuts: &[Cut]) -> Vec<char> {
    let mut out = old.to_vec();
    for cut in cuts.iter().rev() {
        out.splice(cut.old.clone(), new[cut.new.clone()].iter().copied());
    }
    out
}

fn letters(text: &str) -> Vec<char> {
    text.chars().collect()
}

fn joined(base: &str, theirs: &str, mine: &str) -> String {
    let [base, theirs, mine] = [base, theirs, mine].map(letters);
    merged([&base, &theirs, &mine], char::eq, |_, theirs, mine| {
        [theirs, mine].concat()
    })
    .into_iter()
    .collect()
}

#[test]
fn cuts_lead_from_the_old_text_to_the_new_one() {
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
    for round in 0..600 {
        let length = dice.roll(40);
        let old = dice.text(length);
        let new = dice.edited(&old, round % 9);
        let found = cuts(&old, &new, char::eq);
        assert_eq!(applied(&old, &new, &found), new, "{old:?} {found:?}");
    }
}

#[test]
fn a_small_change_gives_a_small_cut() {
    let (old, new) = (
        letters("the harbour at night"),
        letters("the old harbour by night"),
    );
    let found = cuts(&old, &new, char::eq);
    let gone: usize = found.iter().map(|cut| cut.old.len()).sum();
    assert!(gone <= 2, "{found:?}");
}

#[test]
fn two_changes_in_different_places_are_both_kept() {
    assert_eq!(
        joined("one two three", "one big two three", "one two three four"),
        "one big two three four"
    );
    assert_eq!(joined("one two three", "two three", "one two"), "two");
    assert_eq!(joined("ab", "aXb", "aYb"), "aXYb");
    assert_eq!(joined("ab", "aXb", "aXb"), "aXb");
}

#[test]
fn who_changed_nothing_gets_what_the_other_wrote() {
    let mut dice = Dice(77);
    for round in 0..300 {
        let length = dice.roll(30);
        let base = dice.text(length);
        let new = dice.edited(&base, round % 7);
        let never = |_: &[char], _: &[char], _: &[char]| Vec::new();
        assert_eq!(merged([&base, &new, &base], char::eq, never), new);
        assert_eq!(merged([&base, &base, &new], char::eq, never), new);
        assert_eq!(merged([&base, &new, &new], char::eq, never), new);
    }
}

#[test]
fn every_stretch_covers_all_three_texts_without_a_gap() {
    let mut dice = Dice(4242);
    for round in 0..600 {
        let length = dice.roll(30);
        let base = dice.text(length);
        let (theirs, mine) = (dice.edited(&base, round % 6), dice.edited(&base, round % 5));
        let them = cuts(&base, &theirs, char::eq);
        let me = cuts(&base, &mine, char::eq);
        let mut ends = [0, 0, 0];
        for part in stretches(base.len(), &them, &me) {
            let spans = [&part.base, &part.theirs, &part.mine];
            assert_eq!(spans.map(|span| span.start), ends, "{part:?}");
            ends = spans.map(|span| span.end);
        }
        assert_eq!(ends, [base.len(), theirs.len(), mine.len()]);
    }
}

#[test]
fn a_place_moves_with_the_text_around_it() {
    let (old, new) = (letters("one two"), letters("a one big two"));
    let found = cuts(&old, &new, char::eq);
    assert_eq!(moved(&found, 7), 13);
    assert_eq!(moved(&found, 1), 3);
}

#[test]
fn a_word_leaves_as_a_word() {
    let (old, new) = (letters("one two three"), letters("one three"));
    let apart = |letter: &char| !letter.is_alphanumeric();
    let found = cuts_at_edges(&old, &new, char::eq, apart);
    assert_eq!(
        found,
        vec![Cut {
            old: 3..7,
            new: 3..3
        }]
    );
    let found = cuts_at_edges(&new, &old, char::eq, apart);
    assert_eq!(
        found,
        vec![Cut {
            old: 3..3,
            new: 3..7
        }]
    );
    let mut dice = Dice(99);
    for round in 0..600 {
        let length = dice.roll(40);
        let old = dice.text(length);
        let new = dice.edited(&old, round % 9);
        let found = cuts_at_edges(&old, &new, char::eq, |letter| *letter == 'a');
        assert_eq!(applied(&old, &new, &found), new);
    }
}
