use acloud::ErrorKind;
use acloud::db::{save, statement};
use acloud::farewell::{Decided, Farewell, GivenTo, Thing};
use acloud::prelude::*;

use crate::access::belongs_to;
use crate::tables::Project;
use crate::{index, tidying};

const OWN: [&str; 5] = [
    "DELETE FROM wish WHERE person = $1",
    "DELETE FROM mentioned WHERE person = $1",
    "DELETE FROM shelf WHERE person = $1",
    "DELETE FROM habit WHERE person = $1",
    "DELETE FROM kept_pdf WHERE person = $1",
];

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::farewell::{Decided, Farewell};
    use acloud::files::Node;
    use acloud::prelude::*;

    use crate::links;

    #[on(platform::FILE_CHANGED)]
    fn file_changed(node: Node) -> Result<()> {
        links::changed(&node)
    }

    #[on(platform::FILE_REMOVED)]
    fn file_removed(node: Node) -> Result<()> {
        links::changed(&node)
    }

    #[on(platform::FOLDER_WITHDRAWN)]
    fn folder_withdrawn(node: Node) -> Result<()> {
        links::changed(&node)
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(gone: Farewell) -> Result<()> {
        super::settle(&gone)
    }

    #[on(platform::THING_HANDED_OVER)]
    fn handed_over(thing: Decided) -> Result<()> {
        super::handed_over(&thing)
    }

    #[on(platform::THING_DELETED)]
    fn deleted(thing: Decided) -> Result<()> {
        super::deleted(&thing)
    }
}

fn settle(gone: &Farewell) -> Result<()> {
    let given_to = gone.given_to()?;
    for thing in gone.things()? {
        let mut heirs = heirs(&thing, &given_to)?.into_iter();
        let is_given = loop {
            match heirs.next() {
                None => break false,
                Some(to) if hand_over(gone, &thing, &to)? => break true,
                Some(_) => {}
            }
        };
        if is_given || !thing.shares.is_empty() {
            continue;
        }
        if given_to != GivenTo::Nobody {
            leave(gone, &thing)?;
        } else {
            drop_project(thing.id.parse()?)?;
            gone.unregister(&thing)?;
        }
    }
    for own in OWN {
        statement(own).bind(gone.person().to_owned()).execute()?;
    }
    Ok(())
}

fn leave(gone: &Farewell, thing: &Thing) -> Result<()> {
    let Some(project) = Project::find(thing.id.parse()?)? else {
        return gone.unregister(thing);
    };
    match gone.leave(thing, &project.title, None) {
        Err(why) if why.kind() == ErrorKind::Conflict => {
            acloud::log::warn!("project {} is not left: {}", thing.id, why.message());
            Ok(())
        }
        done => done,
    }
}

fn drop_project(project: Id) -> Result<()> {
    if Project::find(project)?.is_none() {
        return Ok(());
    }
    Project::delete(project)?;
    tidying::soon()?;
    save()
}

fn project_of(thing: &Decided) -> Result<Id> {
    match thing.kind() {
        <Project as Table>::NAME => Ok(thing.id().parse()?),
        kind => Err(Error::internal(format!("nothing is known of a {kind}"))),
    }
}

fn handed_over(thing: &Decided) -> Result<()> {
    let project = project_of(thing)?;
    let Some(owner) = thing.new_owner()? else {
        return Ok(());
    };
    belongs_to(project, &owner)?;
    statement("DELETE FROM findable WHERE project = $1")
        .bind(project)
        .execute()?;
    index::soon(project)
}

fn deleted(thing: &Decided) -> Result<()> {
    drop_project(project_of(thing)?)
}

fn heirs(thing: &Thing, given_to: &GivenTo) -> Result<Vec<String>> {
    let mut heirs = match given_to {
        GivenTo::Person(id) => vec![id.clone()],
        _ => Vec::new(),
    };
    if thing.shares.is_empty() {
        return Ok(heirs);
    }
    let project: Id = thing.id.parse()?;
    let writing: Vec<String> = Project::item(project).people("share")?;
    let wrote: Vec<(String,)> = statement(
        "SELECT person FROM (
             SELECT changed_by AS person, changed_at AS at FROM project WHERE id = $1
             UNION ALL
             SELECT one, made_at FROM version, jsonb_array_elements_text(people) AS one
             WHERE project = $1) AS held
         GROUP BY person ORDER BY max(at) DESC",
    )
    .bind(project)
    .rows()?;
    let last = wrote.into_iter().map(|(person,)| person);
    heirs.extend(last.filter(|person| writing.contains(person)));
    let rest = writing.iter().filter(|person| !heirs.contains(person));
    let rest: Vec<String> = rest.cloned().collect();
    heirs.extend(rest);
    Ok(heirs)
}

fn hand_over(gone: &Farewell, thing: &Thing, to: &str) -> Result<bool> {
    match gone.hand_over(thing, to) {
        Err(why) if matches!(why.kind(), ErrorKind::Conflict | ErrorKind::Denied) => {
            acloud::log::warn!("project {} is not handed over: {}", thing.id, why.message());
            Ok(false)
        }
        Err(why) => Err(why),
        Ok(()) => {
            belongs_to(thing.id.parse()?, to)?;
            save()?;
            Ok(true)
        }
    }
}
