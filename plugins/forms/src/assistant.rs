use acloud::db::statement;
use acloud::prelude::*;
use acloud::tools::Outcome;

use crate::results::summary::{self, Summed};
use crate::results::{self, Only, asked};
use crate::tables::{Form, Results};
use crate::{for_me, hiding, rights, sending, views};

const MOST_FORMS: i64 = 50;
const MOST_TEXT: usize = 30_000;
const MOST_WORDS: usize = 300;

#[data]
struct Known {
    id: Id,
    title: String,
    state: String,
    answers: Option<i64>,
}

#[data]
struct Read {
    form: Known,
    intro: String,
    questions: Vec<String>,
}

#[data]
struct Told {
    form: Known,
    questions: Vec<Summed>,
}

fn cut(text: &str, bytes: usize) -> String {
    text[..text.floor_char_boundary(bytes)].to_owned()
}

fn counted(form: Id) -> Result<Option<i64>> {
    let may = Results::item(form).can("view")?;
    may.then(|| sending::count(form)).transpose()
}

fn known(form: &Form) -> Result<Known> {
    Ok(Known {
        id: form.id,
        title: form.title.clone(),
        state: form.state.clone(),
        answers: counted(form.id)?,
    })
}

fn line(form: &Known) -> String {
    let answers = form.answers;
    let count = answers.map_or_else(String::new, |count| format!(", {count} answers"));
    format!("{}: {} ({}{count})", form.id, form.title, form.state)
}

fn list(word: Option<String>) -> Result<Outcome> {
    let found: Vec<(Id, String, String)> = statement(
        r#"SELECT "id", "title", "state" FROM "form"
           WHERE "id" IN (SELECT "value"::bigint FROM jsonb_array_elements_text($1))
             AND "deleted_at" IS NULL AND position(lower($2) in lower("title")) > 0
           ORDER BY "edited_at" DESC LIMIT $3"#,
    )
    .bind(views::ids("form", "view")?)
    .bind(word.unwrap_or_default().trim().to_owned())
    .bind(MOST_FORMS)
    .rows()?;
    let shown = found.into_iter().map(|(id, title, state)| {
        Ok(Known {
            answers: counted(id)?,
            id,
            title,
            state,
        })
    });
    let shown = shown.collect::<Result<Vec<Known>>>()?;
    let head = format!("{} forms", shown.len());
    let lines: Vec<String> = shown.iter().map(line).collect();
    Outcome::new([vec![head], lines].concat().join("\n")).data(&shown)
}

fn read(id: Id) -> Result<Outcome> {
    let form = rights::held(id)?.form;
    let asked = form.paper.items.iter().filter(|item| item.kind.is_asked());
    let questions: Vec<String> = asked
        .map(|item| {
            let options: Vec<&str> = item.options.iter().map(|one| one.text.as_str()).collect();
            let options = if options.is_empty() {
                String::new()
            } else {
                format!(": {}", options.join(", "))
            };
            cut(&format!("{}{options}", item.title), MOST_WORDS)
        })
        .collect();
    let read = Read {
        form: known(&form)?,
        intro: form.head.intro.clone(),
        questions,
    };
    let text = [
        line(&read.form),
        read.intro.clone(),
        read.questions.join("\n"),
    ]
    .join("\n");
    Outcome::new(cut(&text, MOST_TEXT)).data(&read)
}

fn summed(one: &Summed) -> String {
    let average = one.average.map(|mean| format!("average {mean:.1}"));
    let bars = one.bars.iter().filter(|bar| bar.count > 0);
    let bars = bars.map(|bar| match bar.label.as_str() {
        "" => format!("other {}", bar.count),
        label => format!("{label} {}", bar.count),
    });
    let words = one.words.iter().map(|bar| {
        let text = cut(&bar.label, MOST_WORDS);
        if bar.count == 1 {
            text
        } else {
            format!("{text} (x{})", bar.count)
        }
    });
    let parts: Vec<String> = average.into_iter().chain(bars).chain(words).collect();
    format!("{} ({}): {}", one.title, one.answered, parts.join("; "))
}

fn summary_of(id: Id) -> Result<Outcome> {
    let form = results::held(id)?.form;
    let questions = summary::of(&form, &asked(&form), &Only::default())?;
    let form = known(&form)?;
    let mut lines = vec![line(&form)];
    let hidden = hiding::hidden(form.id)?;
    if hidden > 0 {
        lines.push(format!(
            "{hidden} answers are not counted here yet: without names they come in groups of five."
        ));
    }
    lines.extend(questions.iter().map(summed));
    let text = cut(&lines.join("\n"), MOST_TEXT);
    Outcome::new(text).data(&Told { form, questions })
}

fn waiting() -> Result<Outcome> {
    let mine = for_me::show()?;
    let fill = mine.fill.iter();
    let fill = fill.map(|one| format!("To fill in: {} (/f/{})", one.title, one.id));
    let decide = mine.decide.iter();
    let decide =
        decide.map(|one| format!("To decide: {}, {} (/a/{})", one.title, one.name, one.code));
    let lines: Vec<String> = fill.chain(decide).collect();
    if lines.is_empty() {
        return Ok(Outcome::new("Nothing is waiting."));
    }
    Ok(Outcome::new(lines.join("\n")))
}

#[acloud::tools]
pub mod tools {
    use acloud::prelude::*;
    use acloud::tools::Outcome;

    #[tool(
        read,
        about(
            en = "List the forms the person made or works on, the last changed first. A word limits it to titles that contain it.",
            de = "Listet die Formulare, die die Person gemacht hat oder an denen sie mitarbeitet, zuletzt geänderte zuerst. Ein Wort beschränkt auf Titel, die es enthalten."
        )
    )]
    fn list_forms(word: Option<String>) -> Result<Outcome> {
        super::list(word)
    }

    #[tool(
        read,
        about(
            en = "Read a form by its number: its text and its questions with their choices.",
            de = "Liest ein Formular nach seiner Nummer: Text und Fragen mit ihren Antwortmöglichkeiten."
        )
    )]
    fn read_form(form: i64) -> Result<Outcome> {
        super::read(form.into())
    }

    #[tool(
        read,
        about(
            en = "Read the summary of the answers of a form by its number: counts, averages and the last written words. Names of those who answered are not in it.",
            de = "Liest die Auswertung eines Formulars nach seiner Nummer: Anzahlen, Durchschnitte und zuletzt geschriebene Worte. Wer geantwortet hat, steht nicht darin."
        )
    )]
    fn read_summary(form: i64) -> Result<Outcome> {
        super::summary_of(form.into())
    }

    #[tool(
        read,
        about(
            en = "List the forms the person still has to fill in and the requests waiting for their decision. Filling in and deciding is done by the person.",
            de = "Listet Formulare, die die Person noch ausfüllen soll, und Anträge, die auf ihre Entscheidung warten. Ausfüllen und entscheiden muss die Person selbst."
        )
    )]
    fn list_waiting() -> Result<Outcome> {
        super::waiting()
    }
}
