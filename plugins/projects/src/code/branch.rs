use acloud::prelude::*;
use acloud::{live, secrets, servers};

use super::hosts::Host;
use super::{Happened, record, sources};
use crate::access::Level;
use crate::rules::web::named;
use crate::tables::Project;
use crate::{fail, issue};

const LONGEST: usize = 200;
const SERVERS: &str = "code";

#[acloud::data]
pub struct BranchInput {
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub from: String,
    pub back: String,
}

fn is_sound(name: &str) -> bool {
    let is_wrong = |c: char| c.is_whitespace() || c.is_control() || "~^:?*[\\#%&\"<>".contains(c);
    !name.is_empty()
        && name.chars().count() <= LONGEST
        && !name.chars().any(is_wrong)
        && !["..", "//", "@{", "/."]
            .iter()
            .any(|part| name.contains(part))
        && !name.starts_with(['-', '/', '.'])
        && !name.ends_with(['/', '.'])
        && name.split('/').all(|part| !part.ends_with(".lock"))
}

fn checked(name: &str) -> Result<&str> {
    let name = name.trim();
    if is_sound(name) {
        return Ok(name);
    }
    Err(fail::invalid(
        "A branch has a name without spaces and without signs such as ~ ^ : ? * [.",
        "Der Name eines Branches hat keine Leerzeichen und keine Zeichen wie ~ ^ : ? * [.",
    ))
}

pub fn is_possible(kind: &str, page: &str) -> Result<bool> {
    let host = Host::of(kind, page);
    if page.is_empty() || !secrets::is_set(host.key)? {
        return Ok(false);
    }
    let is_entered = || -> Result<bool> {
        let entered = servers::list(SERVERS)?;
        Ok(entered.iter().any(|one| named(one) == host.server()))
    };
    Ok(host.is_named() || is_entered()?)
}

pub fn create(id: i64, input: &BranchInput) -> Result<()> {
    let loaded = issue::load(id, Level::Member)?;
    let name = checked(&input.name)?;
    let from = match input.from.trim() {
        "" => "",
        from => checked(from)?,
    };
    let project = loaded.project.id.get();
    let source = sources::one(project, &input.kind)?.ok_or_else(fail::not_found)?;
    if !is_possible(&source.kind, &source.page)? {
        return Err(fail::not_found());
    }
    let host = Host::of(&source.kind, &source.page);
    host.create(name, from)?;
    let made = Happened {
        kind: "branch",
        reference: format!("{}#{name}", source.repository),
        title: name.to_owned(),
        url: host.branch_page(name),
        state: "open",
        author: acloud::me()?.name,
        at: None,
        names: String::new(),
        commit: String::new(),
    };
    record::keep(&loaded.issue, &made)?;
    live::changed(&Project::item(project))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_git_would_refuse_is_refused_before_anybody_is_asked() {
        for name in ["WEB-1-rope", "feature/WEB-1", "größe", "v1.2"] {
            assert!(is_sound(name), "{name}");
        }
        for name in [
            "", "a b", "a..b", "-a", "a/", "a.lock", "a~1", "a//b", "x?y", ".a",
        ] {
            assert!(!is_sound(name), "{name}");
        }
    }
}
