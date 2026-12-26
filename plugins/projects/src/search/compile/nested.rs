use std::cell::Cell;
use std::collections::BTreeSet;

use acloud::prelude::*;

use super::super::ast::Value;
use super::super::values::text_of;
use super::super::{QueryError, filters, run};
use super::scope::Scope;

const DEEPEST: u32 = 4;

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

struct Inside;

impl Inside {
    fn enter() -> Result<Self> {
        if DEPTH.get() >= DEEPEST {
            return Err(QueryError::new(
                "filters may lead to each other at most four times, and never back to themselves",
                "Filter dürfen höchstens viermal aufeinander verweisen und nie auf sich selbst",
                0,
            )
            .into());
        }
        DEPTH.set(DEPTH.get() + 1);
        Ok(Self)
    }
}

impl Drop for Inside {
    fn drop(&mut self) {
        DEPTH.set(DEPTH.get().saturating_sub(1));
    }
}

pub fn found(scope: &Scope<'_>, values: &[Value]) -> Result<BTreeSet<String>> {
    let inside = Inside::enter()?;
    let mut found = BTreeSet::new();
    for value in values {
        let name = text_of(value)?;
        let query = filters::query_of(name)?.ok_or_else(|| {
            QueryError::new(
                format!("unknown filter {name}"),
                format!("Unbekannter Filter {name}"),
                0,
            )
        })?;
        let ids = run::every(&query, scope.visible())?;
        found.extend(ids.iter().map(i64::to_string));
    }
    drop(inside);
    Ok(found)
}
