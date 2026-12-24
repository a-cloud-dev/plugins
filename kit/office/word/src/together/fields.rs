use std::sync::Arc;

use office_bridge::together::tree::{change, changed, merge_as, merge_numbered};
use office_bridge::together::{Clash, Merged};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use wordcraft_engine::doc::Document;

fn read<T: Serialize>(value: &T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| error.to_string())
}

fn written<T: DeserializeOwned>(value: Value) -> Result<T, String> {
    serde_json::from_value(value).map_err(|error| error.to_string())
}

macro_rules! fields {
    ($($name:ident),*; shared $($shared:ident),*; numbered $($numbered:ident),*) => {
        pub fn differing(old: &Document, new: &Document) -> Result<Map<String, Value>, String> {
            let mut steps = Map::new();
            let mut note = |name: &str, step: Option<Value>| {
                steps.extend(step.map(|step| (name.to_owned(), step)));
            };
            $(if old.$name != new.$name {
                note(stringify!($name), change(&read(&old.$name)?, &read(&new.$name)?));
            })*
            $(if !Arc::ptr_eq(&old.$shared, &new.$shared) && old.$shared != new.$shared {
                note(stringify!($shared), change(&read(&*old.$shared)?, &read(&*new.$shared)?));
            })*
            $(if old.$numbered != new.$numbered {
                note(stringify!($numbered), change(&read(&old.$numbered)?, &read(&new.$numbered)?));
            })*
            Ok(steps)
        }

        pub fn apply(document: &mut Document, steps: &Map<String, Value>) -> Result<(), String> {
            for (name, step) in steps {
                match name.as_str() {
                    $(stringify!($name) => {
                        document.$name = written(changed(&read(&document.$name)?, step)?)?;
                    })*
                    $(stringify!($shared) => {
                        document.$shared = Arc::new(written(changed(&read(&*document.$shared)?, step)?)?);
                    })*
                    $(stringify!($numbered) => {
                        document.$numbered = written(changed(&read(&document.$numbered)?, step)?)?;
                    })*
                    _ => return Err(format!("{name} is not known")),
                }
            }
            Ok(())
        }

        pub fn merge(out: &mut Document, [base, theirs, mine]: [&Document; 3]) -> Merged<()> {
            $(out.$name = merge_as(&base.$name, &theirs.$name, &mine.$name)?;)*
            $(out.$shared = if Arc::ptr_eq(&base.$shared, &mine.$shared) {
                theirs.$shared.clone()
            } else if Arc::ptr_eq(&base.$shared, &theirs.$shared) {
                mine.$shared.clone()
            } else {
                Arc::new(merge_as(&*base.$shared, &*theirs.$shared, &*mine.$shared)?)
            };)*
            $(out.$numbered = if base.$numbered == mine.$numbered {
                theirs.$numbered.clone()
            } else {
                let all = [&base.$numbered, &theirs.$numbered, &mine.$numbered].map(read);
                let [Ok(base), Ok(theirs), Ok(mine)] = all else {
                    return Err(Clash(stringify!($numbered).into()));
                };
                written(merge_numbered(&base, &theirs, &mine)?).map_err(Clash)?
            };)*
            Ok(())
        }
    };
}

fields! {
    last_section, revisions, settings, core, sources, custom_props,
    footnote_separators, endnote_separators, glossary;
    shared styles, numbering;
    numbered comments
}

pub fn quiet(document: &Document, like: &Document) -> Document {
    let mut out = document.clone();
    out.settings.zoom.clone_from(&like.settings.zoom);
    out.core.modified.clone_from(&like.core.modified);
    out.core
        .last_modified_by
        .clone_from(&like.core.last_modified_by);
    out.core.revision = like.core.revision;
    out
}
