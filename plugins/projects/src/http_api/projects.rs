use acloud::prelude::*;

use crate::project::config::{self, ConfigView};
use crate::project::directory::{self, ProjectView};
use crate::project::members::{self, Candidates, MemberView, Person, SetMember};
use crate::project::{self, CreateProject, UpdateProject, change};

#[acloud::data]
struct Listing {
    #[serde(default)]
    q: String,
    #[serde(default)]
    archived: bool,
}

#[acloud::data]
struct Text {
    #[serde(default)]
    q: String,
}

#[acloud::data]
struct Star {
    starred: bool,
}

#[get("/directory", read_only)]
fn list(query: Query<Listing>) -> Result<Json<Vec<ProjectView>>> {
    directory::list(&query.q, query.archived).map(Json)
}

#[post("/")]
fn create(input: Json<CreateProject>) -> Result<Json<ProjectView>> {
    let created = project::create(input.0)?;
    directory::view(created.id.get()).map(Json)
}

#[get("/{project}", read_only)]
fn show(project: String) -> Result<Json<ProjectView>> {
    directory::view(directory::resolve(&project)?).map(Json)
}

#[put("/{project}")]
fn update(project: String, input: Json<UpdateProject>) -> Result<Json<ProjectView>> {
    let id = directory::resolve(&project)?;
    project::update(id, input.0)?;
    directory::view(id).map(Json)
}

#[delete("/{project}")]
fn remove(project: String) -> Result<()> {
    project::remove(directory::resolve(&project)?)
}

#[put("/{project}/star")]
fn star(project: String, input: Json<Star>) -> Result<()> {
    project::star(directory::resolve(&project)?, input.starred)
}

#[get("/{project}/members", read_only)]
fn member_list(project: String) -> Result<Json<Vec<MemberView>>> {
    members::list(directory::resolve(&project)?).map(Json)
}

#[put("/{project}/members")]
fn set_member(project: String, input: Json<SetMember>) -> Result<Json<Vec<MemberView>>> {
    members::set(directory::resolve(&project)?, input.0).map(Json)
}

#[delete("/{project}/members/{member}")]
fn remove_member(project: String, member: i64) -> Result<Json<Vec<MemberView>>> {
    members::remove(directory::resolve(&project)?, member).map(Json)
}

#[get("/{project}/candidates", read_only)]
fn candidates(project: String, query: Query<Text>) -> Result<Json<Candidates>> {
    members::candidates(directory::resolve(&project)?, &query.q).map(Json)
}

#[get("/{project}/people", read_only)]
fn people(project: String, query: Query<Text>) -> Result<Json<Vec<Person>>> {
    members::mentionable(directory::resolve(&project)?, &query.q).map(Json)
}

#[get("/{project}/config", read_only)]
fn show_config(project: String) -> Result<Json<ConfigView>> {
    config::view(directory::resolve(&project)?).map(Json)
}

#[post("/{project}/config")]
fn change_config(project: String, input: Json<change::ConfigChange>) -> Result<Json<ConfigView>> {
    let id = directory::resolve(&project)?;
    change::apply(id, input.0)?;
    config::view(id).map(Json)
}
