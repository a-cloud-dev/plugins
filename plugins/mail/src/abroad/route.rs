use super::Fate;
use crate::store::parse_address;

const MOST_HOSTS: usize = 5;
const CLOSED: &str = "the domain does not accept mail";

pub struct Host {
    pub preference: u16,
    pub name: String,
}

pub enum Known {
    Hosts(Vec<Host>),
    Itself,
    Closed,
    Nowhere,
}

fn never(reason: &str) -> Fate {
    Fate::Never(reason.to_owned())
}

pub fn order(domain: &str, known: Known) -> Result<Vec<String>, Fate> {
    let mut found = match known {
        Known::Hosts(found) => found,
        Known::Itself => return Ok(vec![domain.to_owned()]),
        Known::Closed => return Err(never(CLOSED)),
        Known::Nowhere => return Err(never("the domain could not be found")),
    };
    found.sort_by_key(|host| host.preference);
    let mut names: Vec<String> = Vec::new();
    for host in found {
        let name = host.name.trim_end_matches('.').to_ascii_lowercase();
        let is_name = parse_address(&format!("a@{name}")).is_some();
        if is_name && !names.contains(&name) {
            names.push(name);
        }
    }
    names.truncate(MOST_HOSTS);
    match names.is_empty() {
        true => Err(never(CLOSED)),
        false => Ok(names),
    }
}
