use acloud::db::statement;
use acloud::prelude::*;

use super::queue::hold;
use super::{At, owner};
use crate::foreign::FarPlace;
use crate::store::{self, INBOX, OWN, Turn};
use crate::tables::{FarFolder, NewFarFolder};
use crate::wishes;

const MOST_NAMES: u32 = 50;
const WINDOW: i64 = 300;

#[data]
#[derive(Clone)]
pub struct Laid {
    pub far: String,
    pub kind: String,
    pub shelf: i64,
}

#[data]
pub struct Looked {
    pub folder: i64,
    pub is_same: bool,
}

#[data]
#[derive(Clone, Copy)]
pub struct Counted {
    pub validity: u32,
    pub next: Option<u32>,
    pub count: u32,
}

fn known(mailbox: i64) -> Result<Vec<FarFolder>> {
    let all = FarFolder::query().filter(FarFolder::MAILBOX.eq(mailbox));
    all.order_by("id").all()
}

fn made(person: &str, name: &str) -> Result<i64> {
    for number in 1..MOST_NAMES {
        let name = match number {
            1 => name.to_owned(),
            number => format!("{name} {number}"),
        };
        match store::create(person, &name) {
            Err(error) if error.kind() == acloud::ErrorKind::Conflict => {}
            made => return Ok(made?.id.into()),
        }
    }
    Err(Error::conflict("too many folders have this name"))
}

pub fn lay(id: i64, round: i64, folders: Vec<FarPlace>) -> Result<Vec<Laid>> {
    let person = owner(hold(id, round)?.id);
    if !folders.iter().any(|one| one.kind == INBOX) {
        return Err(Error::invalid("a mailbox without an inbox"));
    }
    let known = known(id)?;
    let mut laid = Vec::new();
    for one in folders {
        let before = known.iter().rfind(|row| row.far == one.far);
        let shelf = match before {
            Some(row) => row.shelf,
            None if one.kind == OWN => made(&person, &one.name)?,
            None => store::of_kind(&person, &one.kind)?.id.into(),
        };
        laid.push(Laid {
            far: one.far,
            kind: one.kind,
            shelf,
        });
    }
    let is_listed = |row: &FarFolder| laid.iter().any(|one| one.far == row.far);
    for row in known.iter().filter(|row| row.gone == is_listed(row)) {
        statement("UPDATE far_folder SET gone = NOT gone, whole = false WHERE id = $1")
            .bind(i64::from(row.id))
            .execute()?;
    }
    Ok(laid)
}

pub fn look(at: &At, laid: &Laid, counted: Counted) -> Result<Looked> {
    hold(at.id, at.round)?;
    let all = known(at.id)?;
    let validity = i64::from(counted.validity);
    let same = |row: &&FarFolder| row.far == laid.far && row.validity == validity;
    if let Some(row) = all.iter().find(same) {
        let next = counted.next.map(i64::from);
        let is_same = row.whole && row.count == i64::from(counted.count) && next == Some(row.next);
        return Ok(Looked {
            folder: row.id.into(),
            is_same,
        });
    }
    let row = FarFolder::insert(NewFarFolder {
        mailbox: at.id,
        far: laid.far.clone(),
        validity,
        shelf: laid.shelf,
        count: 0,
        next: 0,
        whole: false,
        looked: 0,
        stuck: 0,
        stuck_times: 0,
        gone: false,
    })?;
    Ok(Looked {
        folder: row.id.into(),
        is_same: false,
    })
}

pub fn done(at: &At, counted: Counted) -> Result<()> {
    hold(at.id, at.round)?;
    wishes::folder_was_read(at.id, at.folder)?;
    statement("UPDATE far_folder SET whole = true, count = $2, next = $3 WHERE id = $1")
        .bind(at.folder)
        .bind(i64::from(counted.count))
        .bind(i64::from(counted.next.unwrap_or(0)))
        .execute()?;
    statement(
        "UPDATE far_folder o SET gone = true FROM far_folder n
         WHERE n.id = $1 AND o.mailbox = n.mailbox AND o.far = n.far AND o.id <> n.id",
    )
    .bind(at.folder)
    .execute()?;
    Ok(())
}

pub fn windows(at: &At) -> Result<Vec<(i64, i64)>> {
    hold(at.id, at.round)?;
    let below = |most: i64| {
        let found = statement(
            "SELECT min(uid), max(uid) FROM (SELECT uid FROM far_letter
             WHERE folder = $1 AND uid < $2 ORDER BY uid DESC LIMIT $3) l",
        );
        let found = found.bind(at.folder).bind(most).bind(WINDOW);
        let found = found.one::<(Option<i64>, Option<i64>)>()?;
        Ok::<_, Error>(found.and_then(|(first, last)| first.zip(last)))
    };
    let Some(newest) = below(i64::MAX)? else {
        return Ok(Vec::new());
    };
    let row = FarFolder::query().filter(FarFolder::ID.eq(at.folder));
    let looked = row.first()?.map_or(0, |row| row.looked);
    let older = below(looked.min(newest.0))?;
    statement("UPDATE far_folder SET looked = $2 WHERE id = $1")
        .bind(at.folder)
        .bind(older.map_or(newest.0, |(first, _)| first))
        .execute()?;
    Ok([newest].into_iter().chain(older).collect())
}

pub fn drop_empty(mailbox: i64) -> Result<()> {
    let turn = Turn::take(&owner(mailbox.into()))?;
    let gone: Vec<FarFolder> = known(mailbox)?.into_iter().filter(|row| row.gone).collect();
    for row in gone {
        if wishes::is_wanted(row.shelf)? {
            continue;
        }
        FarFolder::delete(row.id)?;
        let shelf = store::find(&turn.person, row.shelf)?;
        let used = statement(
            "SELECT 1 WHERE EXISTS (SELECT 1 FROM slot WHERE folder = $1)
             OR EXISTS (SELECT 1 FROM far_folder WHERE shelf = $1)",
        );
        if shelf.kind == OWN && used.bind(row.shelf).one::<(i32,)>()?.is_none() {
            store::remove_folder(&turn.person, row.shelf)?;
        }
    }
    Ok(())
}
