use acloud::prelude::*;

use super::atoms::{Atom, atom, empty, tried};
use super::names::Known;
use super::tree::{Part, Tree, tree};
use crate::own::{asked, trial};
use crate::shelf::Wanted;

const MOST: usize = 12;
const NOTHING: Option<i64> = Some(0);

enum Rule {
    One(usize),
    Not(Box<Self>),
    All(Vec<Self>),
    Any(Vec<Self>),
}

impl Rule {
    fn holds(&self, mask: usize) -> bool {
        match self {
            Self::One(at) => mask >> at & 1 == 1,
            Self::Not(one) => !one.holds(mask),
            Self::All(parts) => parts.iter().all(|one| one.holds(mask)),
            Self::Any(parts) => parts.iter().any(|one| one.holds(mask)),
        }
    }
}

#[derive(Default)]
pub struct Search {
    pub atoms: Vec<Atom>,
    pub table: String,
    pub words: Vec<String>,
    pub is_cut: bool,
}

struct Meaning<'a> {
    person: &'a str,
    known: Known,
    search: Search,
}

impl Meaning<'_> {
    fn add(&mut self, mut atom: Atom) -> Option<Rule> {
        let at = self.search.atoms.len();
        if at == MOST {
            self.search.is_cut = true;
            return None;
        }
        atom.at = at;
        self.search.atoms.push(atom);
        Some(Rule::One(at))
    }

    fn all(&mut self, parts: &[Tree], is_said: bool) -> Result<Vec<Rule>> {
        let mut rules = Vec::new();
        for part in parts {
            rules.extend(self.rule(part, is_said)?);
        }
        Ok(rules)
    }

    fn rule(&mut self, tree: &Tree, is_said: bool) -> Result<Option<Rule>> {
        Ok(match tree {
            Tree::One(part) => {
                if let (Part::Word(word), true) = (part, is_said) {
                    self.search.words.push(word.clone());
                }
                let atom = atom(self.person, &self.known, part)?;
                self.add(atom)
            }
            Tree::Not(one) => self
                .rule(one, !is_said)?
                .map(|rule| Rule::Not(Box::new(rule))),
            Tree::All(parts) => Some(Rule::All(self.all(parts, is_said)?)),
            Tree::Any(parts) => {
                let rules = self.all(parts, is_said)?;
                (!rules.is_empty()).then_some(Rule::Any(rules))
            }
        })
    }

    fn done(mut self, rules: Vec<Rule>) -> Search {
        let whole = Rule::All(rules);
        let sign = |mask| if whole.holds(mask) { '1' } else { '0' };
        self.search.table = (0..1 << self.search.atoms.len()).map(sign).collect();
        self.search
    }
}

fn read(known: &Known, text: &str) -> Option<Tree> {
    tree(text, &|name| known.named(name).is_some())
}

pub fn plain(text: &str) -> Vec<String> {
    fn add(tree: &Tree, words: &mut Vec<String>) {
        match tree {
            Tree::One(Part::Word(word)) => words.push(word.clone()),
            Tree::One(Part::Field { .. }) | Tree::Not(_) => {}
            Tree::All(parts) | Tree::Any(parts) => {
                parts.iter().for_each(|part| add(part, words));
            }
        }
    }
    let mut words = Vec::new();
    if let Some(tree) = tree(text, &|_| false) {
        add(&tree, &mut words);
    }
    words
}

impl Search {
    pub fn of(person: &str, text: &str) -> Result<Self> {
        Self::of_all(person, &[text], &[])
    }

    pub fn of_all(person: &str, texts: &[&str], words: &[String]) -> Result<Self> {
        let known = Known::of(person, &texts.join(" "))?;
        let mut trees: Vec<Tree> = texts.iter().filter_map(|text| read(&known, text)).collect();
        trees.extend(words.iter().map(|word| Tree::One(Part::Word(word.clone()))));
        let mut meaning = Meaning {
            person,
            known,
            search: Self::default(),
        };
        let rules = meaning.all(&trees, true)?;
        Ok(meaning.done(rules))
    }

    pub fn wanted(person: &str, wanted: &Wanted) -> Result<Self> {
        let known = Known::of(person, &wanted.words)?;
        let tree = read(&known, &wanted.words);
        let mut meaning = Meaning {
            person,
            known,
            search: Self::default(),
        };
        let mut rules = Vec::new();
        for (sort, value) in [
            ("sender", wanted.sender),
            ("kind", wanted.kind),
            ("tag", wanted.tag),
        ] {
            if value == NOTHING {
                rules.extend(meaning.add(empty(sort, None)));
            }
        }
        for one in asked(wanted.own.as_deref().unwrap_or_default()) {
            rules.extend(meaning.add(if one.is_empty {
                empty("own", Some(one.field))
            } else {
                tried(trial(person, &one)?)
            }));
        }
        if let Some(tree) = tree {
            rules.extend(meaning.rule(&tree, true)?);
        }
        Ok(meaning.done(rules))
    }
}

#[cfg(test)]
mod tests {
    use super::{Rule, plain};

    #[test]
    fn a_rule_is_decided_by_what_holds() {
        let rule = Rule::Any(vec![
            Rule::All(vec![Rule::One(0), Rule::Not(Box::new(Rule::One(1)))]),
            Rule::One(2),
        ]);
        let holds: Vec<usize> = (0..8).filter(|mask| rule.holds(*mask)).collect();
        assert_eq!(holds, [1, 4, 5, 6, 7]);
    }

    #[test]
    fn plain_words_leave_out_what_is_not_wanted() {
        assert_eq!(
            plain("Strom -Gas (\"Am Weg\" oder Öl)"),
            ["strom", "am weg", "ol"]
        );
        assert!(plain("-Gas").is_empty());
    }
}
