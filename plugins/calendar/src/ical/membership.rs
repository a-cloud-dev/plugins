use super::Prop;
use super::model::Participant;

const ALONE: &str = "X-ACLOUD-ALONE";

pub fn groups(prop: &Prop) -> Vec<String> {
    let told = prop.param("MEMBER").unwrap_or_default().split(',');
    let named = told.map(|one| one.trim().trim_matches('"').to_owned());
    named.filter(|one| !one.is_empty()).collect()
}

pub fn is_alone(prop: &Prop) -> bool {
    prop.param(ALONE) == Some("TRUE")
}

pub fn written(prop: Prop, before: Option<&Participant>, person: &Participant) -> Prop {
    let was = before.map_or((&[][..], false), |old| {
        (old.member_of.as_slice(), old.invited_alone)
    });
    if was == (person.member_of.as_slice(), person.invited_alone) {
        return prop;
    }
    let quoted = |group: &String| format!("\"{}\"", group.replace('"', ""));
    let groups: Vec<String> = person.member_of.iter().map(quoted).collect();
    let prop = match groups.is_empty() {
        true => prop.without_param("MEMBER"),
        false => prop.with_param("MEMBER", &groups.join(",")),
    };
    match person.invited_alone && !groups.is_empty() {
        true => prop.with_param(ALONE, "TRUE"),
        false => prop.without_param(ALONE),
    }
}
