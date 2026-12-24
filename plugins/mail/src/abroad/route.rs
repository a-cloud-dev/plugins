use super::Fate;
use crate::store::parse_address;

const MOST_HOSTS: usize = 5;

pub struct Host {
    pub preference: u16,
    pub name: String,
}

pub fn order(domain: &str, mut found: Vec<Host>) -> Result<Vec<String>, Fate> {
    if found.is_empty() {
        return Ok(vec![domain.to_owned()]);
    }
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
        true => Err(Fate::Never("the domain does not accept mail".to_owned())),
        false => Ok(names),
    }
}
