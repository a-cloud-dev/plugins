use acloud::prelude::*;

use super::field::{Sort, one};
use super::value::{day, decimal};
use crate::facts::typed;
use crate::folded::folded;

#[derive(Clone, Debug, Default)]
pub struct Trial {
    pub field: Option<i64>,
    pub holds: String,
    pub is_exact: bool,
    pub least: Option<i64>,
    pub most: Option<i64>,
}

macro_rules! worth {
    ($document:literal, $field:literal, $holds:literal, $exact:literal, $least:literal, $most:literal) => {
        concat!(
            " AND (",
            $field,
            r#"::bigint IS NULL OR EXISTS (SELECT 1 FROM "value" v
               WHERE v."document" = "#,
            $document,
            r#" AND v."field" = "#,
            $field,
            " AND CASE WHEN ",
            $holds,
            "::text = '' THEN true WHEN ",
            $exact,
            r#"::boolean THEN v."text" = "#,
            $holds,
            r#" ELSE strpos(v."folded", "#,
            $holds,
            ") > 0 END",
            " AND (",
            $least,
            r#"::bigint IS NULL OR v."amount" >= "#,
            $least,
            ")",
            " AND (",
            $most,
            r#"::bigint IS NULL OR v."amount" <= "#,
            $most,
            ")))"
        )
    };
}
pub(crate) use worth;

pub fn trial(
    person: &str,
    field: Option<i64>,
    holds: Option<&str>,
    (least, most): (Option<&str>, Option<&str>),
) -> Result<Trial> {
    let Some(id) = field else {
        return Ok(Trial::default());
    };
    let field = match one(person, id) {
        Ok(field) => field,
        Err(_) => {
            return Ok(Trial {
                field: Some(0),
                ..Trial::default()
            });
        }
    };
    let bound = |text: Option<&str>| {
        let text = text?.trim();
        match field.sort {
            Sort::Number => decimal(text),
            Sort::Money => typed(text).map(|(cents, _)| cents),
            Sort::Day => day(text),
            _ => None,
        }
    };
    let holds = holds.unwrap_or_default().trim();
    let is_exact = field.sort != Sort::Text;
    Ok(Trial {
        field: Some(id),
        holds: if is_exact {
            holds.to_owned()
        } else {
            folded(holds)
        },
        is_exact,
        least: bound(least),
        most: bound(most),
    })
}
