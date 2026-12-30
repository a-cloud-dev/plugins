#[acloud::export(version = "1.0.0")]
pub mod api {
    use acloud::prelude::*;

    use crate::belonging::{self, Belonging, Shown};

    const MOST_TEAM: usize = 200;

    pub struct Colleague {
        pub person: Option<String>,
        pub name: String,
        pub title: String,
        pub department: String,
    }

    pub struct Standing {
        pub chart: String,
        pub path: String,
        pub title: String,
        pub department: String,
        pub roles: Vec<String>,
        pub lead: Vec<Colleague>,
        pub second_lead: Vec<Colleague>,
        pub deputy: Vec<Colleague>,
        pub team: Vec<Colleague>,
        pub team_size: u32,
    }

    impl From<belonging::Member> for Colleague {
        fn from(member: belonging::Member) -> Self {
            Self {
                person: member.person,
                name: member.name,
                title: member.title,
                department: member.department,
            }
        }
    }

    fn named(members: Vec<belonging::Member>) -> Vec<Colleague> {
        members.into_iter().map(Colleague::from).collect()
    }

    fn standing(shown: &Shown, person: &str) -> Result<Option<Standing>> {
        let sits = |one: &crate::state::Sitting| one.person.as_deref() == Some(person);
        let mut all = shown.looks.iter();
        let Some((seat, look)) = all.find(|(_, look)| look.holders.iter().any(sits)) else {
            return Ok(None);
        };
        let team = shown.members(&Belonging::Team(*seat));
        let chart = &shown.reach.chart;
        Ok(Some(Standing {
            chart: chart.name.clone(),
            path: crate::find::path(chart.id, *seat),
            title: look.title.clone(),
            department: look.department.clone(),
            roles: look.roles.clone(),
            lead: named(shown.holding(look.lead)),
            second_lead: named(shown.holding(look.second)),
            deputy: named(shown.holding(look.deputy)),
            team_size: u32::try_from(team.len())?,
            team: named(team.into_iter().take(MOST_TEAM).collect()),
        }))
    }

    pub fn of(person: String) -> Result<Vec<Standing>> {
        let charts = belonging::charts_of(&person)?;
        let found = charts.iter().map(|shown| standing(shown, &person));
        found.filter_map(Result::transpose).collect()
    }
}
