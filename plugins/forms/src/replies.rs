use acloud::db::statement;
use acloud::pages::{self, Presentation};
use acloud::prelude::*;

use crate::answer::{Values, offered};
use crate::approval::{self, Spoken, StepRow};
use crate::editing::{answers_changed, locked};
use crate::language::refuse;
use crate::quiz::{self, Marks};
use crate::results::{Said, asked, files_of, said};
use crate::rights;
use crate::sending::{self, Door};
use crate::tables::{Answer, Form, Results};
use crate::turns;

#[acloud::view]
pub struct Reply {
    pub code: String,
    pub form: Id,
    pub title: String,
    pub name: Option<String>,
    pub person: Option<String>,
    pub sent_at: Option<Timestamp>,
    pub changed_at: Option<Timestamp>,
    pub said: Vec<Said>,
    pub marks: Option<Marks>,
    pub state: String,
    pub rev: i64,
    pub steps: Vec<StepRow>,
    pub turns: Vec<String>,
    pub maker: bool,
    pub decides: bool,
    pub own: bool,
    pub changes: bool,
    pub earlier: Option<String>,
    pub later: Option<String>,
}

struct Seen {
    answer: Answer,
    form: Form,
    maker: bool,
    own: bool,
    decides: bool,
}

fn seen(code: &str) -> Result<Seen> {
    let found = Answer::query()
        .filter(Answer::CODE.eq(code.to_owned()))
        .first()?;
    let Some(answer) = found else {
        return Err(Error::not_found());
    };
    let form = Form::get(answer.form)?;
    let me = me()?.id;
    let maker = answer.shown && Results::item(form.id).can("view")?;
    let own = answer.person.as_ref() == Some(&me);
    let mine = approval::decider(answer.id, &me)?;
    if form.deleted_at.is_some() || !(maker || own || mine.is_some()) {
        return Err(Error::not_found());
    }
    Ok(Seen {
        decides: !own
            && mine.is_some_and(|mine| !mine.agreed)
            && matches!(answer.state.as_str(), "waiting" | "asked"),
        maker,
        own,
        answer,
        form,
    })
}

fn beside(form: &Form, answer: &Answer, later: bool) -> Result<Option<String>> {
    let sql = match (form.rules.names, later) {
        (true, true) => {
            r#"SELECT "code" FROM "answer" WHERE "form" = $1 AND "shown" AND "id" > $2 AND $3 <> '' ORDER BY "id" LIMIT 1"#
        }
        (true, false) => {
            r#"SELECT "code" FROM "answer" WHERE "form" = $1 AND "shown" AND "id" < $2 AND $3 <> '' ORDER BY "id" DESC LIMIT 1"#
        }
        (false, true) => {
            r#"SELECT "code" FROM "answer" WHERE "form" = $1 AND "shown" AND $2 > 0 AND "code" > $3 ORDER BY "code" LIMIT 1"#
        }
        (false, false) => {
            r#"SELECT "code" FROM "answer" WHERE "form" = $1 AND "shown" AND $2 > 0 AND "code" < $3 ORDER BY "code" DESC LIMIT 1"#
        }
    };
    let found: Option<(String,)> = statement(sql)
        .bind(form.id)
        .bind(answer.id)
        .bind(answer.code.clone())
        .one()?;
    Ok(found.map(|row| row.0))
}

pub fn can_change(form: &Form, answer: &Answer) -> Result<bool> {
    let is_decided = matches!(answer.state.as_str(), "yes" | "no");
    let is_open = matches!(sending::door(form)?, Door::Open | Door::Full);
    Ok(form.rules.change && form.rules.names && !is_decided && is_open)
}

pub fn show(code: &str) -> Result<pages::Answer> {
    let Seen {
        answer,
        form,
        maker,
        own,
        decides,
    } = seen(code)?;
    let files = files_of(std::slice::from_ref(&answer))?;
    let mut said = said(&asked(&form), &answer, &files);
    said.retain(|one| !one.words.is_empty());
    let shows_marks = maker || (own && form.rules.marks_now);
    let marks = quiz::marks(&form, &answer.given, &answer.by_hand);
    let people: Vec<String> = answer.person.iter().cloned().collect();
    let name = acloud::people(&people)?.pop().map(|one| one.name);
    let page = pages::show(&Reply {
        form: form.id,
        title: form.title.clone(),
        sent_at: answer.sent_at,
        changed_at: answer.changed_at,
        person: answer.person.clone().filter(|_| !own),
        name: answer.person.as_ref().map(|_| name.unwrap_or_default()),
        said,
        marks: marks.filter(|_| shows_marks),
        steps: approval::steps(answer.id)?,
        turns: turns::names(&answer)?,
        changes: own && can_change(&form, &answer)?,
        earlier: if maker {
            beside(&form, &answer, true)?
        } else {
            None
        },
        later: if maker {
            beside(&form, &answer, false)?
        } else {
            None
        },
        state: answer.state,
        rev: answer.rev,
        code: answer.code,
        maker,
        decides,
        own,
    })?;
    Ok(files.iter().fold(page, |page, file| {
        let key = format!("file-{}", file.code);
        page.kept_file(&key, &file.blob, Presentation::Download)
    }))
}

pub fn say(code: &str, spoken: &Spoken) -> Result<()> {
    let form = locked(seen(code)?.form.id)?;
    approval::say(&form, &seen(code)?.answer, spoken)
}

#[data]
pub struct Points {
    pub item: String,
    pub points: Option<u32>,
}

pub fn mark(code: &str, given: &Points) -> Result<()> {
    let Seen { form, maker, .. } = seen(code)?;
    if !maker {
        return Err(Error::denied());
    }
    rights::to_edit(form.id)?;
    let form = locked(form.id)?;
    let Seen { mut answer, .. } = seen(code)?;
    let item = form.paper.find(&given.item).ok_or_else(Error::not_found)?;
    if given.points.is_some_and(|points| points > item.points) {
        return Err(refuse(
            "That is more than this question can bring.",
            "Das ist mehr, als diese Frage bringen kann.",
        ));
    }
    match given.points {
        Some(points) => answer.by_hand.0.insert(given.item.clone(), points),
        None => answer.by_hand.0.remove(&given.item),
    };
    answer.update()?;
    answers_changed(form.id)
}

pub fn own_values(form: &Form, person: &str, code: &str) -> Result<Values> {
    let answer = own(form, person, code)?;
    if can_change(form, &answer)? {
        Ok(offered(&form.paper, &answer.given))
    } else {
        Err(Error::not_found())
    }
}

pub fn own(form: &Form, person: &str, code: &str) -> Result<Answer> {
    Answer::query()
        .filter(Answer::FORM.eq(form.id))
        .filter(Answer::PERSON.eq(person.to_owned()))
        .filter(Answer::CODE.eq(code.to_owned()))
        .first()?
        .ok_or_else(Error::not_found)
}
