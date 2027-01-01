use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use acloud::blobs;
use acloud::db::statement;
use acloud::serde_json::{Value, from_str};
use acloud::testing::TestApp;
use acloud::{Error, Result};

#[derive(Default)]
pub struct Apart {
    pub parents: &'static [(&'static str, &'static str)],
    pub whole: &'static [&'static str],
    pub values: &'static [(&'static str, &'static str)],
}

struct Marks {
    parents: BTreeMap<&'static str, &'static str>,
    values: BTreeMap<&'static str, &'static str>,
    goes: BTreeSet<(String, String)>,
    lists: BTreeSet<(String, String)>,
    tables: BTreeMap<String, Vec<Value>>,
}

fn there<T>(found: Option<T>, what: &str) -> Result<T> {
    found.ok_or_else(|| Error::internal(what))
}

fn sources(folder: &Path, text: &mut String) -> Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            sources(&path, text)?;
        } else if path.extension().is_some_and(|kind| kind == "rs") {
            text.push_str(&fs::read_to_string(&path)?);
            text.push('\n');
        }
    }
    Ok(())
}

fn table_name(line: &str) -> Option<String> {
    let name = line.strip_prefix("pub struct ")?.strip_suffix(" {")?;
    let mut table = String::new();
    for letter in name.chars() {
        if letter.is_uppercase() && !table.is_empty() {
            table.push('_');
        }
        table.extend(letter.to_lowercase());
    }
    Some(table)
}

fn name_of(thing: &Value) -> Result<&str> {
    there(thing["name"].as_str(), "no name")
}

fn schema(app: &Path) -> Result<BTreeMap<String, Vec<Value>>> {
    let text = fs::read_to_string(app.join("migrations/schema.json"))?;
    let schema: Value = from_str(&text)?;
    let tables = there(schema["tables"].as_array(), "no tables")?.iter();
    let named = tables.map(|table| {
        let columns = there(table["columns"].as_array(), "no columns")?.clone();
        Ok((name_of(table)?.to_owned(), columns))
    });
    named.collect()
}

impl Marks {
    fn read(apart: &Apart) -> Result<Self> {
        let app = Path::new(env!("CARGO_MANIFEST_DIR"));
        let tables = schema(app)?;
        let mut text = String::new();
        sources(&app.join("src"), &mut text)?;
        let (mut goes, mut lists) = (BTreeSet::new(), BTreeSet::new());
        let (mut is_table, mut is_marked, mut table) = (false, false, None);
        for line in text.lines() {
            if line.starts_with("#[derive(") {
                is_table = line.contains("Table");
            } else if line.starts_with("pub struct ") {
                table = table_name(line).filter(|_| is_table);
                is_table = false;
            } else if line == "}" {
                table = None;
            }
            let Some(table) = &table else { continue };
            is_marked |= line.trim() == "#[person(goes)]";
            let field = line.trim().strip_prefix("pub ");
            if let Some((column, kind)) = field.and_then(|field| field.split_once(": ")) {
                let place = (table.clone(), column.to_owned());
                if kind.contains("Json<Vec<") {
                    lists.insert(place.clone());
                }
                if std::mem::take(&mut is_marked) {
                    goes.insert(place);
                }
            }
        }
        let marks = text.lines().filter(|line| line.trim() == "#[person(goes)]");
        assert_eq!(marks.count(), goes.len(), "a mark is not understood");
        assert!(!goes.is_empty(), "no column says that its row goes");
        for (table, column) in &goes {
            let columns = there(tables.get(table), "a marked table is not in the schema")?;
            assert!(
                columns.iter().any(|one| one["name"] == **column),
                "{table}.{column} is not in the schema"
            );
        }
        Ok(Self {
            parents: apart.parents.iter().copied().collect(),
            values: apart.values.iter().copied().collect(),
            goes,
            lists,
            tables,
        })
    }

    fn held(&self, table: &str, column: &str, person: &str) -> String {
        let template = self.values.get(format!("{table}.{column}").as_str());
        template.map_or(person.to_owned(), |text| text.replace("{person}", person))
    }

    fn left(&self, app: &mut TestApp, person: &str) -> Result<Vec<String>> {
        app.run(|| {
            let mut left = Vec::new();
            for (table, column) in &self.goes {
                let text = format!(r#"SELECT count(*) FROM "{table}" WHERE "{column}" = $1"#);
                let count = statement(text.leak()).bind(self.held(table, column, person));
                if count.one::<(i64,)>()? != Some((0,)) {
                    left.push(format!("{table}.{column}"));
                }
            }
            Ok(left)
        })
    }
}

struct Making<'a> {
    marks: &'a Marks,
    person: &'a str,
    whole: bool,
    number: &'a mut i64,
    parents: BTreeMap<String, i64>,
}

impl Making<'_> {
    fn parent(&mut self, table: &str) -> Result<String> {
        if let Some(id) = self.parents.get(table) {
            return Ok(id.to_string());
        }
        let id = self.insert(table, "")?;
        self.parents.insert(table.to_owned(), id);
        Ok(id.to_string())
    }

    fn value(&mut self, table: &str, column: &Value) -> Result<String> {
        let name = name_of(column)?;
        let place = format!("{table}.{name}");
        let parent = self.marks.parents.get(place.as_str()).copied();
        if let Some(parent) = parent.or(column["references"].as_str()) {
            return self.parent(parent);
        }
        if let Some(text) = self.marks.values.get(place.as_str()) {
            return Ok(format!("'{text}'"));
        }
        Ok(match column["type"].as_str() {
            Some("text") if name == "blob" => {
                let blob = blobs::store("made.txt", "text/plain", b"made")?;
                blob.keep()?;
                format!("'{}'", blob.id)
            }
            Some("text") => format!("'made {}'", self.number),
            Some("bool") => "false".to_owned(),
            Some("timestamp") => "now()".to_owned(),
            Some("bytes") => "''".to_owned(),
            Some("json") => {
                let is_list = self
                    .marks
                    .lists
                    .contains(&(table.to_owned(), name.to_owned()));
                if is_list { "'[]'" } else { "'{}'" }.to_owned()
            }
            _ => self.number.to_string(),
        })
    }

    fn insert(&mut self, table: &str, own: &str) -> Result<i64> {
        let (mut names, mut values) = (Vec::new(), Vec::new());
        for column in &self.marks.tables[table] {
            let name = name_of(column)?;
            let is_marked = || {
                self.marks
                    .goes
                    .contains(&(table.to_owned(), name.to_owned()))
            };
            let is_own = name == own || self.whole && is_marked();
            if !is_own && column["nullable"] == true {
                continue;
            }
            *self.number += 1;
            values.push(if is_own {
                format!("'{}'", self.marks.held(table, name, self.person))
            } else {
                self.value(table, column)?
            });
            names.push(format!(r#""{name}""#));
        }
        let (names, values) = (names.join(", "), values.join(", "));
        let text = format!(r#"INSERT INTO "{table}" ({names}) VALUES ({values}) RETURNING "id""#);
        let made = statement(text.leak()).one::<(i64,)>()?;
        Ok(there(made, "no row is made")?.0)
    }
}

pub fn all_marked_rows_go(
    app: &mut TestApp,
    [person, other]: [&str; 2],
    apart: &Apart,
    leave: impl FnOnce(&mut TestApp),
) -> Result<()> {
    let marks = Marks::read(apart)?;
    let mut number = 900_000;
    for who in [person, other] {
        app.run(|| {
            for (table, column) in &marks.goes {
                let name = format!("{table}.{column}");
                let mut making = Making {
                    marks: &marks,
                    person: who,
                    whole: apart.whole.contains(&name.as_str()),
                    number: &mut number,
                    parents: BTreeMap::new(),
                };
                making.insert(table, column)?;
            }
            Ok(())
        })?;
    }
    let all: Vec<String> = marks
        .goes
        .iter()
        .map(|(table, column)| format!("{table}.{column}"))
        .collect();
    assert_eq!(marks.left(app, person)?, all, "every mark has a row before");
    let of_other = marks.left(app, other)?;
    leave(app);
    assert_eq!(
        marks.left(app, person)?,
        [""; 0],
        "rows of the person are left"
    );
    assert_eq!(
        marks.left(app, other)?,
        of_other,
        "rows of another are gone"
    );
    Ok(())
}
