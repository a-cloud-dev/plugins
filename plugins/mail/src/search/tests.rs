use super::parse::{Expr, Term, day, parse};

fn is(term: Term) -> Expr {
    Expr::Is(term)
}

fn words(text: &str) -> Expr {
    is(Term::Words(text.to_owned()))
}

#[test]
fn words_and_quotes() {
    let found = parse("boat \"red keys\" AND shed");
    let wanted = vec![words("boat"), words("red keys"), words("shed")];
    assert_eq!(found, Expr::All(wanted));
}

#[test]
fn operators_in_both_languages() {
    let lena = is(Term::From("lena".to_owned()));
    assert_eq!(parse("from:lena"), Expr::All(vec![lena.clone()]));
    assert_eq!(parse("Von:Lena"), Expr::All(vec![lena]));
    assert_eq!(
        parse("is:unread has:attachment"),
        Expr::All(vec![is(Term::Unread), is(Term::File)])
    );
    assert_eq!(
        parse("larger:2m"),
        Expr::All(vec![is(Term::Larger(2 * 1024 * 1024))])
    );
    assert_eq!(
        parse("older_than:1y"),
        Expr::All(vec![is(Term::OlderThan(365 * 86_400))])
    );
}

#[test]
fn groups_alternatives_and_exclusions() {
    let one = is(Term::Subject("a".to_owned()));
    let two = is(Term::Subject("b".to_owned()));
    let either = Expr::Any(vec![one.clone(), two.clone()]);
    assert_eq!(
        parse("subject:(a OR b)"),
        Expr::All(vec![Expr::All(vec![either.clone()])])
    );
    assert_eq!(
        parse("subject:a OR subject:b"),
        Expr::All(vec![either.clone()])
    );
    assert_eq!(parse("{subject:a subject:b}"), Expr::All(vec![either]));
    let not = Expr::Not(Box::new(words("c")));
    assert_eq!(
        parse("-c well-known"),
        Expr::All(vec![not, words("well-known")])
    );
}

#[test]
fn what_is_no_operator_stays_a_word() {
    assert_eq!(parse("12:30"), Expr::All(vec![words("12:30")]));
    assert_eq!(
        parse("older_than:soon"),
        Expr::All(vec![words("older_than:soon")])
    );
    assert_eq!(parse(""), Expr::All(Vec::new()));
    assert_eq!(parse(") ( \" {"), parse(") ( \" {"));
}

#[test]
fn days_are_read_in_both_orders() {
    assert_eq!(day("1970-01-02"), Some(86_400));
    assert_eq!(day("2026/12/23"), Some(1_797_984_000));
    assert_eq!(day("23.12.2026"), day("2026-12-23"));
    assert_eq!(day("12/23/2026"), day("2026-12-23"));
    assert_eq!(day("2026-13-01"), None);
}

#[test]
fn words_that_are_looked_for_are_marked_and_unwanted_ones_are_not() {
    let text = |asked: &str| super::marked(&parse(asked)).text;
    assert_eq!(text("Boat \"red keys\" -shed boat"), ["boat", "red keys"]);
    assert_eq!(text("{tea coffee} in:trash larger:2m"), ["tea", "coffee"]);
    assert!(text("\"\"").is_empty());
}

#[test]
fn what_is_asked_of_one_place_is_marked_only_there() {
    let marks = super::marked(&parse("subject:(berth plan) von:Lena cc:jonas boat"));
    assert_eq!(marks.text, ["boat"]);
    assert_eq!(marks.subject, ["berth", "plan", "boat"]);
    assert_eq!(marks.people, ["lena", "jonas", "boat"]);
}
