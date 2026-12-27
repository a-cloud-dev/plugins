use std::collections::BTreeMap;

use acloud::pages::{Answer, show};
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::{Frame, frame};
use crate::forms::{self, Asked, FormInput};

#[acloud::view]
pub struct FillForm {
    pub frame: Frame,
    pub form: Asked,
    pub sent: bool,
}

#[acloud::data]
pub struct FormOpen {
    #[serde(default)]
    pub sent: bool,
}

#[acloud::data]
pub struct FormBody {
    pub form: FormInput,
    pub back: String,
}

#[acloud::data]
pub struct Answers {
    pub answers: BTreeMap<String, Value>,
}

fn shown(id: i64, sent: bool) -> Result<Answer> {
    show(&FillForm {
        frame: frame()?,
        form: forms::asked(id)?,
        sent,
    })
}

#[acloud::pages(part)]
pub mod pages {
    use acloud::pages::{Answer, files};
    use acloud::prelude::*;

    use super::{Answers, FormBody, FormOpen};
    use crate::project::directory::resolve;
    use crate::screens::bodies::Back;
    use crate::screens::return_to;
    use crate::{forms, once};

    #[get("/forms/{id}")]
    fn show_form(id: i64, query: Query<FormOpen>) -> Result<Answer> {
        once::during(|| super::shown(id, query.sent))
    }

    #[post("/forms/{id}")]
    fn hand_in_form(id: i64, input: Json<Answers>) -> Result<Answer> {
        forms::hand_in(id, &input.answers, files())?;
        return_to(&format!("/forms/{id}?sent=true"))
    }

    #[post("/{project}/forms")]
    fn add_form(project: String, input: Json<FormBody>) -> Result<Answer> {
        forms::add(resolve(&project)?, &input.form)?;
        return_to(&input.back)
    }

    #[put("/forms/{id}")]
    fn change_form(id: i64, input: Json<FormBody>) -> Result<Answer> {
        forms::change(id, &input.form)?;
        return_to(&input.back)
    }

    #[delete("/forms/{id}")]
    fn delete_form(id: i64, input: Json<Back>) -> Result<Answer> {
        forms::remove(id)?;
        return_to(&input.back)
    }
}
