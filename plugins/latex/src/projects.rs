use std::collections::BTreeMap;

use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;
use acloud::sharing::accessible;

use crate::access::{Held, Role};
use crate::entries::{self, Holds};
use crate::incoming::{self, Brought};
use crate::language::refuse;
use crate::links;
use crate::people::Names;
use crate::tables::{NewProject, Project};
use crate::{beginning, history, index, long, paths, room, templates, tidying};

const MOST_TITLE: usize = 200;
const MOST_SHOWN: i64 = 1000;
const PROGRAMS: [&str; 2] = ["pdftex", "xetex"];

#[data]
pub struct Listed {
    pub id: Id,
    pub title: String,
    pub owner: String,
    pub is_mine: bool,
    pub role: Role,
    pub starred: bool,
    pub archived: bool,
    pub tags: Vec<String>,
    pub changed_at: Timestamp,
    pub changed_by: String,
    pub trashed: bool,
    pub is_template: bool,
}

#[data]
pub struct ProjectInput {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub main: Option<String>,
    #[serde(default)]
    pub program: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
}

type Found = (
    Id,
    String,
    String,
    Timestamp,
    String,
    Option<Timestamp>,
    bool,
    bool,
    Json<Vec<String>>,
    bool,
);

pub fn list(text: &str) -> Result<Vec<Listed>> {
    let held = accessible("project", "view")?;
    let roles: BTreeMap<String, Role> = held
        .into_iter()
        .filter_map(|one| Some((one.id, Role::of(&one.actions)?)))
        .collect();
    let ids: Vec<i64> = roles.keys().filter_map(|id| id.parse().ok()).collect();
    let me = me()?.id;
    let rows: Vec<Found> = statement(
        "SELECT p.id, p.title, p.owner, p.changed_at, p.changed_by, p.trashed_at,
             coalesce(s.starred, false), coalesce(s.archived, false), coalesce(s.tags, '[]'::jsonb),
             coalesce(p.is_template, false)
         FROM project p LEFT JOIN shelf s ON s.project = p.id AND s.person = $2
         WHERE p.id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
           AND strpos(lower(p.title), lower($3)) > 0
         ORDER BY coalesce(s.starred, false) DESC, p.changed_at DESC LIMIT $4",
    )
    .bind(Json(json!(ids)))
    .bind(me.clone())
    .bind(text.trim().to_owned())
    .bind(MOST_SHOWN)
    .rows()?;
    let known = rows.iter().flat_map(|row| [&row.2, &row.4]);
    let names = Names::of(known.chain([&me]))?;
    let shown = rows.into_iter().filter_map(|row| {
        let (
            id,
            title,
            owner,
            changed_at,
            changed_by,
            trashed_at,
            starred,
            archived,
            tags,
            template,
        ) = row;
        let role = *roles.get(&id.to_string())?;
        let is_shown = trashed_at.is_none() || role == Role::Owner;
        is_shown.then(|| Listed {
            id,
            title,
            owner: names.name(if role == Role::Owner { &me } else { &owner }),
            is_mine: role == Role::Owner,
            role,
            starred,
            archived,
            tags: tags.0,
            changed_at,
            changed_by: names.name(&changed_by),
            trashed: trashed_at.is_some(),
            is_template: template,
        })
    });
    Ok(shown.collect())
}

pub fn clean_title(title: &str) -> Result<String> {
    let words: Vec<&str> = title.split_whitespace().collect();
    let title: String = words.join(" ").chars().take(MOST_TITLE).collect();
    if title.is_empty() {
        return Err(refuse("Give it a name", "Gib einen Namen ein"));
    }
    Ok(title)
}

pub fn make(title: &str, brought: Brought) -> Result<Project> {
    let now = Timestamp::now();
    let me = me()?.id;
    let project = Project::insert(NewProject {
        title: clean_title(title)?,
        main: brought.main,
        program: brought.program,
        language: String::new(),
        owner: me.clone(),
        created_at: now,
        changed_at: now,
        changed_by: me.clone(),
        trashed_at: None,
        saved: 0,
        writers: Json(vec![me]),
        is_template: None,
    })?;
    entries::put_all(project.id, brought.files)?;
    Project::item(project.id).register()?;
    room::begin(project.id)?;
    history::keep(&project, "start")?;
    index::soon(project.id)?;
    Ok(project)
}

pub fn from_template(title: &str, template: &str) -> Result<Project> {
    make(title, templates::brought(template)?)
}

pub struct Came {
    pub project: Project,
    pub left_out: usize,
    pub waiting: Option<Id>,
    pub fetches: bool,
}

impl Came {
    pub fn whole(project: Project) -> Self {
        Self {
            project,
            left_out: 0,
            waiting: None,
            fetches: false,
        }
    }
}

fn from_zip(blob: Blob) -> Result<Came> {
    let name = blob.name.clone();
    let title = name.strip_suffix(".zip").unwrap_or(&name).to_owned();
    let title = if title.trim().is_empty() {
        "LaTeX".to_owned()
    } else {
        title
    };
    let zip = incoming::open(blob.clone())?;
    let mut brought = incoming::from_zip(&zip)?;
    if zip.paths().next().is_none() {
        return Err(refuse(
            "There is nothing in this zip file",
            "In dieser Zip-Datei ist nichts",
        ));
    }
    let left_out = brought.left_out;
    if !brought.waits {
        acloud::blobs::release(&blob.id)?;
        return Ok(Came {
            left_out,
            ..Came::whole(make(&title, brought)?)
        });
    }
    let known: Vec<String> = zip.paths().map(|(_, path)| path.to_lowercase()).collect();
    let packed = paths::clean(&format!("{title}.zip")).unwrap_or_else(|_| "files.zip".to_owned());
    let packed = paths::free(&packed, |path| known.contains(&path.to_lowercase()));
    brought.files.push((packed.clone(), Holds::File(blob)));
    let project = make(&title, brought)?;
    let waiting = entries::at(project.id, &packed)?.map(|entry| entry.id);
    Ok(Came {
        left_out,
        waiting,
        ..Came::whole(project)
    })
}

pub fn is_document(name: &str) -> bool {
    matches!(paths::ending(name).as_str(), "docx" | "md" | "markdown")
}

pub fn from_file(blob: Blob) -> Result<Came> {
    if is_document(&blob.name) {
        return from_document(blob).map(Came::whole);
    }
    from_zip(blob)
}

pub fn with_main(project: &Project) -> Result<()> {
    if entries::at(project.id, &project.main)?.is_some_and(|entry| entry.kind == "text") {
        return Ok(());
    }
    let begun: Vec<(Id, String)> = statement(
        "SELECT id, path FROM entry WHERE project = $1 AND kind = 'text'
         AND strpos(body, $2) > 0 ORDER BY length(path) LIMIT 20",
    )
    .bind(project.id)
    .bind("\\documentclass".to_owned())
    .rows()?;
    let mut texts = Vec::new();
    for (id, path) in begun {
        texts.push((path, Holds::Text(long::read(long::Place::Entry, id)?)));
    }
    let (main, program) = beginning::started(&texts);
    statement("UPDATE project SET main = $2, program = $3 WHERE id = $1")
        .bind(project.id)
        .bind(main)
        .bind(program)
        .execute()
        .map(drop)
}

fn from_document(blob: Blob) -> Result<Project> {
    let path = paths::clean(blob.name.rsplit(['/', '\\']).next().unwrap_or_default())?;
    let title = path.rsplit_once('.').map_or("LaTeX", |(name, _)| name);
    let title = title.to_owned();
    let mut room = entries::MOST_TEXTS;
    let used = blob.id.clone();
    let holds = entries::holding(&path, blob, &mut room)?;
    if matches!(holds, Holds::Text(_)) {
        acloud::blobs::release(&used)?;
    }
    let brought = Brought {
        files: vec![(path, holds)],
        main: String::new(),
        program: "pdftex".to_owned(),
        left_out: 0,
        waits: false,
    };
    make(&title, brought)
}

pub fn from_text(blob: &Blob) -> Result<Project> {
    let text = (blob.size <= entries::MOST_TEXT as u64)
        .then(|| blob.bytes())
        .transpose()?
        .and_then(|bytes| entries::readable(&bytes));
    let text = text.ok_or_else(|| {
        refuse(
            "This file is not a text this app can read",
            "Diese Datei ist kein Text, den diese App lesen kann",
        )
    })?;
    let path = paths::clean(&blob.name)?;
    let title = path
        .rsplit_once('.')
        .map_or(path.as_str(), |(name, _)| name);
    let brought = Brought {
        program: beginning::program_of(&text, &[]).to_owned(),
        main: path.clone(),
        files: vec![(path.clone(), Holds::Text(text))],
        left_out: 0,
        waits: false,
    };
    make(title, brought)
}

pub fn copy(held: &Held, title: &str) -> Result<Project> {
    history::hold(held.project.id)?;
    let mut files = Vec::new();
    for entry in entries::of(held.project.id)? {
        let holds = match (links::copy_of(&entry), entries::blob_of(&entry)?) {
            (Some(link), _) => link,
            (None, Some(blob)) => Holds::File(blob),
            (None, None) if entry.kind == "folder" => Holds::Folder,
            (None, None) => Holds::Text(entry.body()?),
        };
        files.push((entry.path, holds));
    }
    let brought = Brought {
        files,
        main: held.project.main.clone(),
        program: held.project.program.clone(),
        left_out: 0,
        waits: false,
    };
    make(title, brought)
}

pub fn change(project: Project, input: ProjectInput) -> Result<()> {
    let id = project.id;
    let title = input.title.as_deref().map(clean_title).transpose()?;
    if let Some(main) = input.main.as_deref().filter(|main| !main.is_empty()) {
        let found = entries::at(id, main)?;
        found
            .filter(|entry| entry.kind == "text")
            .ok_or_else(Error::not_found)?;
    }
    let program = input.program.filter(|one| PROGRAMS.contains(&one.as_str()));
    let changed = Project {
        title: title.unwrap_or(project.title),
        main: input.main.unwrap_or(project.main),
        program: program.unwrap_or(project.program),
        language: input.language.unwrap_or(project.language),
        ..project
    };
    changed.update()?;
    index::soon(id)?;
    acloud::live::changed(Subject::new("project", id))
}

pub fn offer(project: &Project, is_on: bool) -> Result<()> {
    statement("UPDATE project SET is_template = $2 WHERE id = $1")
        .bind(project.id)
        .bind(is_on)
        .execute()?;
    acloud::live::changed(Subject::new("project", project.id))
}

pub fn trash(project: &Project, is_in: bool) -> Result<()> {
    statement("UPDATE project SET trashed_at = $2 WHERE id = $1")
        .bind(project.id)
        .bind(is_in.then(Timestamp::now))
        .execute()?;
    index::soon(project.id)?;
    acloud::live::changed(Subject::new("project", project.id))
}

pub fn delete(project: &Project) -> Result<()> {
    if project.trashed_at.is_none() {
        return Err(Error::denied());
    }
    index::drop_all(project.id)?;
    Project::item(project.id).live().clear()?;
    Project::delete(project.id)?;
    tidying::soon()?;
    Project::item(project.id).unregister()
}
