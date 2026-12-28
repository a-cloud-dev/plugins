use acloud::prelude::*;

use super::parse::{Expr, Term};

const MOST: usize = 20;
const LONGEST: usize = 100;

#[data]
#[derive(Default)]
pub struct Sought {
    pub text: Vec<String>,
    pub subject: Vec<String>,
    pub people: Vec<String>,
}

pub fn marked(expr: &Expr) -> Sought {
    let mut found = Sought::default();
    collect(expr, &mut found);
    found
}

fn keep(into: &mut Vec<String>, words: &str) {
    let is_fit = !words.is_empty() && words.chars().count() <= LONGEST;
    if is_fit && into.len() < MOST && !into.iter().any(|held| held == words) {
        into.push(words.to_owned());
    }
}

fn collect(expr: &Expr, into: &mut Sought) {
    match expr {
        Expr::All(parts) | Expr::Any(parts) => parts.iter().for_each(|part| collect(part, into)),
        Expr::Is(Term::Words(words)) => {
            for place in [&mut into.text, &mut into.subject, &mut into.people] {
                keep(place, words);
            }
        }
        Expr::Is(Term::Subject(words)) => keep(&mut into.subject, words),
        Expr::Is(Term::From(who) | Term::To(who) | Term::Cc(who)) => keep(&mut into.people, who),
        Expr::Not(_) | Expr::Is(_) => {}
    }
}
