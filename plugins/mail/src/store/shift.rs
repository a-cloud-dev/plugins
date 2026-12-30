use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;

use super::arrive::uids;
use super::held::release;
use super::settle::settle;
use super::turn::{Turn, numbers};

struct Spot {
    id: i64,
    folder: i64,
    uid: i64,
    letter: i64,
    talk: i64,
}

fn spots(turn: &Turn, letters: &[i64]) -> Result<Vec<Spot>> {
    let found = statement(
        "SELECT p.id, p.folder, p.uid, p.letter, l.talk FROM slot p JOIN letter l ON l.id = p.letter
         WHERE l.person = $1 AND p.letter = ANY(cast(cast($2 AS text) AS bigint[]))
         ORDER BY l.arrived_at, p.letter, p.id",
    )
    .bind(turn.person.clone())
    .bind(numbers(letters))
    .rows::<(i64, i64, i64, i64, i64)>()?;
    let spots = found
        .into_iter()
        .map(|(id, folder, uid, letter, talk)| Spot {
            id,
            folder,
            uid,
            letter,
            talk,
        });
    Ok(spots.collect())
}

fn drop(turn: &Turn, ids: &[i64]) -> Result<()> {
    statement(
        "WITH gone AS (
            DELETE FROM slot WHERE id = ANY(cast(cast($1 AS text) AS bigint[])) RETURNING folder, uid
        ), moved AS (
            UPDATE shelf f SET seq = $2 WHERE f.id IN (SELECT g.folder FROM gone g) RETURNING f.id
        )
        INSERT INTO expunged (folder, uid, seq) SELECT folder, uid, $2 FROM gone ORDER BY folder, uid",
    )
    .bind(numbers(ids))
    .bind(turn.seq)
    .execute()?;
    Ok(())
}

fn forget(letters: &[i64]) -> Result<Vec<i64>> {
    let gone = statement(
        "DELETE FROM letter l WHERE l.id = ANY(cast(cast($1 AS text) AS bigint[]))
         AND NOT EXISTS (SELECT 1 FROM slot p WHERE p.letter = l.id) RETURNING l.id, l.blob",
    )
    .bind(numbers(letters))
    .rows::<(i64, String)>()?;
    let blobs: BTreeSet<&str> = gone.iter().map(|(_, blob)| blob.as_str()).collect();
    for blob in blobs {
        release(blob)?;
    }
    Ok(gone.into_iter().map(|(letter, _)| letter).collect())
}

fn talks(spots: &[&Spot]) -> Vec<i64> {
    spots.iter().map(|spot| spot.talk).collect()
}

fn copy(turn: &Turn, ids: &[i64], to: i64) -> Result<Vec<(i64, i64)>> {
    let count = i64::try_from(ids.len()).unwrap_or(i64::MAX);
    if count == 0 {
        return Ok(Vec::new());
    }
    let first = uids(turn, to, count)?;
    statement(
        "WITH asked AS (
            SELECT id, row_number() OVER () AS place
            FROM unnest(cast(cast($1 AS text) AS bigint[])) id
        ), made AS (
            INSERT INTO slot (folder, uid, letter, seq, seen, answered, flagged, deleted, draft, keywords, since)
            SELECT $2, $3 + a.place - 1, p.letter, $4, p.seen, p.answered, p.flagged, false, p.draft, p.keywords, now()
            FROM asked a JOIN slot p ON p.id = a.id ORDER BY a.place
            RETURNING uid
        )
        SELECT p.uid, $3 + a.place - 1 FROM asked a JOIN slot p ON p.id = a.id ORDER BY a.place",
    )
    .bind(numbers(ids))
    .bind(to)
    .bind(first)
    .bind(turn.seq)
    .rows::<(i64, i64)>()
}

pub fn link(turn: &Turn, letter: i64, to: i64) -> Result<()> {
    let all = spots(turn, &[letter])?;
    if all.iter().any(|spot| spot.folder == to) {
        return Ok(());
    }
    copy(
        turn,
        &all.iter().take(1).map(|spot| spot.id).collect::<Vec<_>>(),
        to,
    )?;
    settle(turn, &talks(&all.iter().collect::<Vec<_>>()))
}

pub struct Unlinked {
    pub taken: Vec<i64>,
    pub gone: Vec<i64>,
}

pub fn unlink(turn: &Turn, letters: &[i64], from: i64) -> Result<Unlinked> {
    let all = spots(turn, letters)?;
    let old: Vec<&Spot> = all.iter().filter(|spot| spot.folder == from).collect();
    drop(turn, &old.iter().map(|spot| spot.id).collect::<Vec<_>>())?;
    let taken = old.iter().map(|spot| spot.letter).collect();
    let gone = forget(letters)?;
    settle(turn, &talks(&old))?;
    Ok(Unlinked { taken, gone })
}

pub fn move_letters(turn: &Turn, letters: &[i64], to: i64) -> Result<()> {
    let all = spots(turn, letters)?;
    let mut there: BTreeSet<i64> = all
        .iter()
        .filter(|spot| spot.folder == to)
        .map(|spot| spot.letter)
        .collect();
    let new: Vec<i64> = all
        .iter()
        .filter(|spot| there.insert(spot.letter))
        .map(|spot| spot.id)
        .collect();
    copy(turn, &new, to)?;
    let old: Vec<&Spot> = all.iter().filter(|spot| spot.folder != to).collect();
    drop(turn, &old.iter().map(|spot| spot.id).collect::<Vec<_>>())?;
    settle(turn, &talks(&old))
}

pub fn leave(turn: &Turn, letters: &[i64], from: i64, bin: i64) -> Result<()> {
    let all = spots(turn, letters)?;
    let kept: BTreeSet<i64> = all
        .iter()
        .filter(|spot| spot.folder != from)
        .map(|spot| spot.letter)
        .collect();
    let old: Vec<&Spot> = all.iter().filter(|spot| spot.folder == from).collect();
    let alone: Vec<i64> = old
        .iter()
        .filter(|spot| !kept.contains(&spot.letter))
        .map(|spot| spot.id)
        .collect();
    copy(turn, &alone, bin)?;
    drop(turn, &old.iter().map(|spot| spot.id).collect::<Vec<_>>())?;
    settle(turn, &talks(&old))
}

pub fn remove(turn: &Turn, letters: &[i64]) -> Result<()> {
    let all = spots(turn, letters)?;
    drop(turn, &all.iter().map(|spot| spot.id).collect::<Vec<_>>())?;
    forget(letters)?;
    settle(turn, &talks(&all.iter().collect::<Vec<_>>()))
}

fn at(turn: &Turn, folder: i64, uids: &[i64], deleted: bool) -> Result<Vec<Spot>> {
    let found = statement(
        "SELECT p.id, p.uid, p.letter, l.talk FROM slot p JOIN letter l ON l.id = p.letter
         WHERE l.person = $1 AND p.folder = $2 AND (NOT $4 OR p.deleted)
         AND p.uid = ANY(cast(cast($3 AS text) AS bigint[])) ORDER BY p.uid",
    )
    .bind(turn.person.clone())
    .bind(folder)
    .bind(numbers(uids))
    .bind(deleted)
    .rows::<(i64, i64, i64, i64)>()?;
    let spots = found.into_iter().map(|(id, uid, letter, talk)| Spot {
        id,
        folder,
        uid,
        letter,
        talk,
    });
    Ok(spots.collect())
}

pub fn expire(turn: &Turn, folder: i64, uids: &[i64]) -> Result<Vec<i64>> {
    let found = at(turn, folder, uids, false)?;
    drop(turn, &found.iter().map(|spot| spot.id).collect::<Vec<_>>())?;
    let gone = forget(&found.iter().map(|spot| spot.letter).collect::<Vec<_>>())?;
    settle(turn, &talks(&found.iter().collect::<Vec<_>>()))?;
    Ok(gone)
}

pub fn expunge(turn: &Turn, folder: i64, uids: &[i64]) -> Result<Vec<i64>> {
    let found = at(turn, folder, uids, true)?;
    drop(turn, &found.iter().map(|spot| spot.id).collect::<Vec<_>>())?;
    forget(&found.iter().map(|spot| spot.letter).collect::<Vec<_>>())?;
    settle(turn, &talks(&found.iter().collect::<Vec<_>>()))?;
    Ok(found.into_iter().map(|spot| spot.uid).collect())
}

pub fn transfer(
    turn: &Turn,
    (from, uids): (i64, &[i64]),
    to: i64,
    keep: bool,
) -> Result<Vec<(i64, i64)>> {
    let found = at(turn, from, uids, false)?;
    let ids: Vec<i64> = found.iter().map(|spot| spot.id).collect();
    let pairs = copy(turn, &ids, to)?;
    if !keep {
        drop(turn, &ids)?;
    }
    settle(turn, &talks(&found.iter().collect::<Vec<_>>()))?;
    Ok(pairs)
}
