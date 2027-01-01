use acloud::ErrorKind;
use acloud::blobs::{self, Blob, Upload};
use acloud::files::{self, Entry};
use acloud::prelude::*;

use super::plan::{Done, Loss, Outcome, Plan, Source, Unlocking};
use super::source::{Held, beside, contents, held, writable};
use crate::inbox::{put, take_in};
use crate::pdf::{Document, Leaf, Shape, Sink, Trouble, bound};
use crate::queue::{MOST_BYTES, whole};
use crate::source::keep_all;

const MEDIA_TYPE: &str = "application/pdf";
const LONGEST: usize = 500;

pub fn save(plan: &Plan) -> Result<Done> {
    let person = me()?.id;
    let results = plan.results()?;
    let ids: Vec<i64> = plan.sources.iter().map(|source| source.id).collect();
    let held = held(&person, &ids)?;
    let contents = match contents(&held, &plan.sources)? {
        Ok(contents) => contents,
        Err(outcome) => return Ok(outcome.into()),
    };
    let mut sources = Vec::with_capacity(contents.len());
    for bytes in contents {
        match Document::open(bytes) {
            Ok(document) if document.is_guarded() => return Ok(Outcome::Guarded.into()),
            Ok(document) => sources.push(document),
            Err(trouble) => return Ok(Outcome::from(trouble).into()),
        }
    }
    let [first, ..] = held.as_slice() else {
        return Err(Error::not_found());
    };
    if let Some(loss) = Loss::of(&sources, &results).filter(|_| !plan.anyway) {
        return Ok(loss.into());
    }
    give(&person, first, plan.folder.as_deref(), (sources, &results))
}

pub fn unlock(id: i64, asked: &Unlocking) -> Result<Done> {
    let person = me()?.id;
    if asked.password.is_empty() || asked.password.len() > LONGEST {
        return Ok(Outcome::Locked.into());
    }
    let held = held(&person, &[id])?;
    if !held.iter().all(|one| one.is_locked) {
        return Ok(Outcome::Guarded.into());
    }
    let source = Source {
        id,
        version: asked.version.clone(),
    };
    let bytes = match contents(&held, &[source])? {
        Ok(contents) => contents.concat(),
        Err(outcome) => return Ok(outcome.into()),
    };
    let document = match Document::unlocked(bytes, &asked.password) {
        Ok(document) => document,
        Err(trouble) => return Ok(Outcome::from(trouble).into()),
    };
    let leaf = |page| Leaf {
        source: 0,
        page,
        turns: 0,
    };
    let all = [(0..document.pages()).map(leaf).collect()];
    let sources = vec![document];
    if let Some(loss) = Loss::of(&sources, &all).filter(|_| !asked.anyway) {
        return Ok(loss.into());
    }
    give(&person, &held[0], asked.folder.as_deref(), (sources, &all))
}

fn give(
    person: &str,
    first: &Held,
    chosen: Option<&str>,
    (sources, results): (Vec<Document>, &[Vec<Leaf>]),
) -> Result<Done> {
    let is_replaced = writable(&first.file)?.is_some();
    let beside_it = usize::from(is_replaced);
    let folder = if results.len() > beside_it {
        match beside(person, first, chosen)? {
            Some(folder) => Some(folder.id),
            None => return Ok(Outcome::Asks.into()),
        }
    } else {
        None
    };
    let made = match written(sources, results)? {
        Ok(made) => made,
        Err(trouble) => return Ok(Outcome::from(trouble).into()),
    };
    let mut new = Vec::with_capacity(made.len());
    if let Some(folder) = &folder {
        for blob in &made[beside_it..] {
            new.push(put(folder, (&first.name, ".pdf"), blob)?);
        }
    }
    let replaced = if is_replaced {
        replace(first, &made[0])?
    } else {
        None
    };
    if let Some(folder) = &folder {
        take_in(person, folder, &new)?;
    }
    let is_changed = is_replaced && replaced.is_none();
    if let Some(entry) = replaced {
        keep_all(&[entry], person, first.place)?;
    }
    Ok(Done {
        outcome: if is_changed {
            Outcome::Changed
        } else {
            Outcome::Saved
        },
        replaced: is_replaced && !is_changed,
        made: new.into_iter().map(|entry| entry.name).collect(),
        loss: None,
    })
}

type Made = std::result::Result<Vec<Blob>, Trouble>;

struct Writing {
    upload: Upload,
    fault: Option<Error>,
}

impl Sink for Writing {
    fn take(&mut self, bytes: &[u8]) {
        if self.fault.is_none() {
            self.fault = self.upload.write(bytes).err();
        }
    }
}

fn written(sources: Vec<Document>, results: &[Vec<Leaf>]) -> Result<Made> {
    let mut made: Vec<(Blob, Shape)> = Vec::with_capacity(results.len());
    for leaves in results {
        let mut writing = Writing {
            upload: blobs::create("pages.pdf", MEDIA_TYPE)?,
            fault: None,
        };
        let shape = match bound(&sources, leaves, &mut writing) {
            Ok(shape) => shape,
            Err(trouble) => return Ok(Err(trouble)),
        };
        if let Some(fault) = writing.fault {
            return Err(fault);
        }
        let blob = writing.upload.finish()?;
        if blob.size > MOST_BYTES {
            return Ok(Err(Trouble::TooLarge));
        }
        made.push((blob, shape));
    }
    drop(sources);
    let mut sound = Vec::with_capacity(made.len());
    for (blob, shape) in made {
        if !shape.fits(whole(&blob)?) {
            return Ok(Err(Trouble::Damaged));
        }
        sound.push(blob);
    }
    Ok(Ok(sound))
}

fn replace(first: &Held, blob: &Blob) -> Result<Option<Entry>> {
    match files::replace(&first.file, blob, &first.version) {
        Ok(entry) => Ok(Some(entry)),
        Err(error) if matches!(error.kind(), ErrorKind::Conflict) => Ok(None),
        Err(error) => Err(error),
    }
}
