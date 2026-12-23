use super::parse::{Expr, Term};

const MOST: usize = 20;
const LONGEST: usize = 100;

pub fn marked(expr: &Expr) -> Vec<String> {
    let mut found = Vec::new();
    collect(expr, &mut found);
    found.truncate(MOST);
    found
}

fn collect(expr: &Expr, into: &mut Vec<String>) {
    match expr {
        Expr::All(parts) | Expr::Any(parts) => parts.iter().for_each(|part| collect(part, into)),
        Expr::Is(
            Term::Words(text)
            | Term::From(text)
            | Term::To(text)
            | Term::Cc(text)
            | Term::Subject(text),
        ) if !text.is_empty() && text.chars().count() <= LONGEST && !into.contains(text) => {
            into.push(text.clone());
        }
        Expr::Not(_) | Expr::Is(_) => {}
    }
}
