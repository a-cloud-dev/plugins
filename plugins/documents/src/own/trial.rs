use acloud::prelude::*;

use super::field::{Sort, one};
use super::value::{day, decimal};
use crate::address::decoded;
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    pub field: i64,
    pub holds: String,
    pub least: String,
    pub most: String,
    pub is_empty: bool,
}

pub fn asked(text: &str) -> Vec<Asked> {
    let one = |one: &str| {
        let mut parts = one.split(',').map(decoded);
        let field = parts.next()?.parse().ok()?;
        let mut next = || parts.next().unwrap_or_default();
        Some(Asked {
            field,
            holds: next(),
            least: next(),
            most: next(),
            is_empty: next() == "empty",
        })
    };
    text.split(';').filter_map(one).collect()
}

pub fn trial(person: &str, asked: &Asked) -> Result<Trial> {
    let Ok(field) = one(person, asked.field) else {
        return Ok(Trial {
            field: Some(0),
            ..Trial::default()
        });
    };
    let bound = |text: &str| {
        let text = text.trim();
        match field.sort {
            Sort::Number => decimal(text),
            Sort::Money => typed(text).map(|(cents, _)| cents),
            Sort::Day => day(text),
            _ => None,
        }
    };
    let holds = asked.holds.trim();
    let is_exact = field.sort != Sort::Text;
    Ok(Trial {
        field: Some(field.id),
        holds: if is_exact {
            holds.to_owned()
        } else {
            folded(holds)
        },
        is_exact,
        least: bound(&asked.least),
        most: bound(&asked.most),
    })
}

#[cfg(test)]
mod tests {
    use super::{Asked, asked};

    #[test]
    fn several_fields_are_read_from_one_line() {
        let found = asked("21,Gro%C3%9Fe%2C F%C3%A4hre,,;22,,1.5,;x,1;23,,,,empty");
        let wanted = [
            Asked {
                field: 21,
                holds: "Große, Fähre".to_owned(),
                ..Asked::default()
            },
            Asked {
                field: 22,
                least: "1.5".to_owned(),
                ..Asked::default()
            },
            Asked {
                field: 23,
                is_empty: true,
                ..Asked::default()
            },
        ];
        assert_eq!(found, wanted);
        assert!(asked("").is_empty());
    }
}
