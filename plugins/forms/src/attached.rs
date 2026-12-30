use std::io::BufRead;

use acloud::Uuid;
use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use crate::answer::Values;
use crate::language::refuse;
use crate::tables::{AnswerFile, NewAnswerFile};

pub fn copied(name: &str, content: &Blob) -> Result<Blob> {
    let mut copy = blobs::create(name, &content.media_type)?;
    let mut source = content.reader();
    loop {
        let part = source.fill_buf()?;
        let length = part.len();
        if length == 0 {
            return copy.finish();
        }
        copy.write(part)?;
        source.consume(length);
    }
}

fn plain_name(number: usize, name: &str) -> String {
    let ending = name.rsplit_once('.').map(|(_, ending)| ending);
    let is_plain =
        |ending: &&str| ending.len() <= 5 && ending.bytes().all(|b| b.is_ascii_alphanumeric());
    ending
        .filter(is_plain)
        .map_or_else(|| number.to_string(), |ending| format!("{number}.{ending}"))
}

fn sent_file<'a>(files: &'a [Blob], id: &str) -> Result<&'a Blob> {
    let found = files.iter().find(|file| file.id == id);
    found.ok_or_else(|| {
        refuse(
            "A file did not arrive. Choose it again.",
            "Eine Datei ist nicht angekommen. Wähle sie noch einmal.",
        )
    })
}

pub fn without_names(mut values: Values, files: &[Blob]) -> Result<(Values, Vec<Blob>)> {
    let mut plain = Vec::new();
    for sent in values.values_mut().flat_map(|value| &mut value.files) {
        let file = sent_file(files, &sent.id)?;
        let copy = copied(&plain_name(plain.len() + 1, &file.name), file)?;
        sent.id.clone_from(&copy.id);
        sent.name.clone_from(&copy.name);
        sent.size = copy.size;
        plain.push(copy);
    }
    Ok((values, plain))
}

pub fn let_go(kept: Vec<AnswerFile>, values: &Values) -> Result<Vec<AnswerFile>> {
    let is_named = |file: &AnswerFile| {
        let value = values.get(&file.item);
        value.is_some_and(|value| value.files.iter().any(|sent| sent.id == file.blob))
    };
    let (kept, gone): (Vec<_>, Vec<_>) = kept.into_iter().partition(is_named);
    for file in gone {
        blobs::release(&file.blob)?;
        AnswerFile::delete(file.id)?;
    }
    Ok(kept)
}

pub fn keep(answer: Id, values: &Values, files: &[Blob], kept: &[AnswerFile]) -> Result<()> {
    for (item, value) in values {
        for sent in &value.files {
            let is_kept = |file: &AnswerFile| file.blob == sent.id && file.item == *item;
            if kept.iter().any(is_kept) {
                continue;
            }
            let file = sent_file(files, &sent.id)?;
            file.keep()?;
            AnswerFile::insert(NewAnswerFile {
                answer,
                code: Uuid::random().to_string(),
                item: item.clone(),
                name: file.name.clone(),
                blob: file.id.clone(),
            })?;
        }
    }
    Ok(())
}
