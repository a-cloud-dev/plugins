use acloud::prelude::*;
use acloud::{ErrorKind, Timestamp, log};

use crate::dates::invited;
use crate::ical::{self, Answer};
use crate::provider::{self, Batch, Key};
use crate::tables::Signer;

fn enter(answer: &Answer) -> Result<bool> {
    let held = provider::calendars()?;
    let keys: Vec<Key> = held
        .iter()
        .filter(|found| found.role.can_write())
        .map(|found| Key::new(&found.id, &answer.uid))
        .collect();
    let now = Timestamp::now();
    let mut is_entered = false;
    for object in provider::get(&keys)? {
        if let Some(data) = answer.applied(&object.data, now)? {
            Batch::new().quietly().replace(&object, data).apply()?;
            is_entered = true;
        }
    }
    Ok(is_entered)
}

fn is_proven(answer: &Answer, sender: &str, signer: Option<&Signer>) -> bool {
    answer.is_from(sender)
        || signer
            .zip(answer.proof.as_deref())
            .is_some_and(|(signer, proof)| signer.proves((&answer.uid, &answer.guest), proof))
}

fn unless_changed(done: Result<bool>) -> Result<bool> {
    match done {
        Err(error) if error.kind() == ErrorKind::Conflict => Err(error),
        Err(error) => {
            log::warn!("a mail about an event was not entered: {}", error.message());
            Ok(false)
        }
        done => done,
    }
}

fn entered(answers: &[Answer]) -> Result<usize> {
    let mut count = 0;
    for answer in answers {
        count += usize::from(unless_changed(enter(answer))?);
    }
    Ok(count)
}

pub fn arrived(text: &str, sender: &str) -> Result<bool> {
    if ical::is_answer(text) {
        let mut answers = ical::answers(text, Some(sender));
        let signer = Signer::known()?;
        answers.retain(|answer| is_proven(answer, sender, signer.as_ref()));
        return Ok(entered(&answers)? > 0);
    }
    unless_changed(invited::follow(text, sender))
}

pub fn by_hand(text: &str) -> Result<usize> {
    entered(&ical::answers(text, None))
}
