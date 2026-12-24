use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::{Map, Value};

use super::Action;
use super::given::{self, Filling};
use crate::project::own_fields::renewed;
use crate::tables::{Rule, Transition};

fn change(action: &mut Action, field: i64, changed: &Map<String, Value>) -> Result<bool> {
    if action.kind != "value" {
        return Ok(false);
    }
    let given: Filling = given::read(&action.argument)?;
    let value = renewed(&given.value, changed);
    if given.field != field || value == given.value {
        return Ok(false);
    }
    action.argument = given::kept(&Filling { field, value })?;
    Ok(true)
}

pub fn revalue(project: i64, field: i64, changed: &Map<String, Value>) -> Result<()> {
    for mut rule in Rule::query().filter(Rule::PROJECT_ID.eq(project)).all()? {
        let mut is_changed = false;
        for action in rule.steps.0.iter_mut().flat_map(|step| &mut step.actions) {
            is_changed |= change(action, field, changed)?;
        }
        if is_changed {
            rule.update()?;
        }
    }
    let steps = Transition::query()
        .filter(Transition::PROJECT_ID.eq(project))
        .filter(Transition::GATE.is_not_null())
        .all()?;
    for mut step in steps {
        let mut is_changed = false;
        if let Some(Json(gate)) = &mut step.gate {
            for action in &mut gate.actions {
                is_changed |= change(action, field, changed)?;
            }
        }
        if is_changed {
            step.update()?;
        }
    }
    Ok(())
}
