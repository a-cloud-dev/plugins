use acloud::prelude::*;
use acloud::tools::Outcome;

use crate::belonging::{self, Belonging, Member, Shown};
use crate::state::Look;
use crate::text::key;

const MOST_FOUND: usize = 10;
const MOST_TOLD: usize = 200;

#[data]
struct Led {
    chart: String,
    name: String,
    title: String,
    department: String,
    lead: Vec<Member>,
    second_lead: Vec<Member>,
    deputy: Vec<Member>,
}

#[data]
struct Gathered {
    chart: String,
    people: Vec<Member>,
    count: usize,
}

fn is_named(look: &Look, words: &[&str]) -> bool {
    let names = look.holders.iter().map(|one| key(&one.name));
    names
        .into_iter()
        .any(|name| words.iter().all(|word| name.contains(word)))
}

fn led(shown: &Shown, look: &Look) -> Led {
    Led {
        chart: shown.reach.chart.name.clone(),
        name: look.label(),
        title: look.title.clone(),
        department: look.department.clone(),
        lead: shown.holding(look.lead),
        second_lead: shown.holding(look.second),
        deputy: shown.holding(look.deputy),
    }
}

fn names(members: &[Member]) -> String {
    let all = members.iter().map(|one| match one.title.as_str() {
        "" => one.name.clone(),
        title => format!("{} ({title})", one.name),
    });
    all.collect::<Vec<_>>().join(", ")
}

fn sentence(one: &Led) -> String {
    let mut parts = vec![if one.lead.is_empty() {
        "nobody above".to_owned()
    } else {
        format!("led by {}", names(&one.lead))
    }];
    if !one.second_lead.is_empty() {
        parts.push(format!("second lead {}", names(&one.second_lead)));
    }
    if !one.deputy.is_empty() {
        parts.push(format!("deputy {}", names(&one.deputy)));
    }
    format!("{}, {}: {}", one.name, one.chart, parts.join("; "))
}

fn gathered(of: impl Fn(&Shown) -> Vec<Member>) -> Result<Outcome> {
    let found: Vec<Gathered> = belonging::charts()?
        .iter()
        .map(|shown| {
            let mut people = of(shown);
            let count = people.len();
            people.truncate(MOST_TOLD);
            Gathered {
                chart: shown.reach.chart.name.clone(),
                people,
                count,
            }
        })
        .filter(|one| one.count > 0)
        .collect();
    if found.is_empty() {
        return Outcome::new("Nobody was found.").data(&found);
    }
    let lines = found.iter().map(|one| {
        format!(
            "{}, {} people: {}",
            one.chart,
            one.count,
            names(&one.people)
        )
    });
    Outcome::new(lines.collect::<Vec<_>>().join("\n")).data(&found)
}

#[acloud::tools]
pub mod answers {
    use super::{
        Belonging, Led, MOST_FOUND, Outcome, Result, belonging, gathered, is_named, key, led,
        sentence,
    };

    #[tool(
        read,
        about(
            en = "Say who leads a person in the org chart, who is their second lead and who stands in for them. Give the name or a part of it.",
            de = "Sagt, wer eine Person im Organigramm führt, wer ihre zweite Leitung ist und wer sie vertritt. Gib den Namen oder einen Teil davon an."
        )
    )]
    fn who_leads(person: String) -> Result<Outcome> {
        let wanted = key(&person);
        let words: Vec<&str> = wanted.split(' ').filter(|word| !word.is_empty()).collect();
        if words.is_empty() {
            return Ok(Outcome::new("Give a name."));
        }
        let charts = belonging::charts()?;
        let found: Vec<Led> = charts
            .iter()
            .flat_map(|shown| shown.looks.values().map(move |look| (shown, look)))
            .filter(|(_, look)| is_named(look, &words))
            .take(MOST_FOUND)
            .map(|(shown, look)| led(shown, look))
            .collect();
        if found.is_empty() {
            return Outcome::new("Nobody of this name was found.").data(&found);
        }
        let lines: Vec<String> = found.iter().map(sentence).collect();
        Outcome::new(lines.join("\n")).data(&found)
    }

    #[tool(
        read,
        about(
            en = "List the people of a department in the org chart. Give the name of the department.",
            de = "Nennt die Personen einer Abteilung im Organigramm. Gib den Namen der Abteilung an."
        )
    )]
    fn who_is_in(department: String) -> Result<Outcome> {
        gathered(|shown| shown.members(&Belonging::Department(&department)))
    }

    #[tool(
        read,
        about(
            en = "List the people who hold a role in the org chart, such as First aid.",
            de = "Nennt die Personen, die im Organigramm eine Rolle haben, etwa Erste Hilfe."
        )
    )]
    fn who_has_role(role: String) -> Result<Outcome> {
        gathered(|shown| shown.members(&Belonging::Role(&role)))
    }
}
