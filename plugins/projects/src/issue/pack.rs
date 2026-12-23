use std::collections::HashSet;
use std::io::BufRead;

use acloud::blobs::{self, Blob, Upload};
use acloud::prelude::*;

const IN_UTF8: u16 = 0x0800;
const FIRST_OF_1980: u16 = 0x0021;
const VERSION: u16 = 20;
const MOST: u64 = 100 * 1024 * 1024;

struct Packed {
    name: String,
    check: u32,
    size: u32,
    start: u32,
}

fn stepped(check: u32, byte: u8) -> u32 {
    (0..8).fold(check ^ u32::from(byte), |value, _| {
        if value & 1 == 1 {
            (value >> 1) ^ 0xEDB8_8320
        } else {
            value >> 1
        }
    })
}

fn table() -> Vec<u32> {
    (0..=u8::MAX).map(|byte| stepped(0, byte)).collect()
}

fn summed(table: &[u32], check: u32, bytes: &[u8]) -> u32 {
    bytes.iter().fold(check, |check, byte| {
        let at = (check as u8 ^ byte) as usize;
        table.get(at).copied().unwrap_or_default() ^ (check >> 8)
    })
}

fn read(file: &Blob, mut take: impl FnMut(&[u8]) -> Result<()>) -> Result<()> {
    let mut reader = file.reader();
    loop {
        let piece = reader
            .fill_buf()
            .map_err(|error| Error::internal(error.to_string()))?;
        if piece.is_empty() {
            return Ok(());
        }
        let length = piece.len();
        take(piece)?;
        reader.consume(length);
    }
}

fn check_of(table: &[u32], file: &Blob) -> Result<u32> {
    let mut check = u32::MAX;
    read(file, |bytes| {
        check = summed(table, check, bytes);
        Ok(())
    })?;
    Ok(!check)
}

fn named(used: &mut HashSet<String>, wanted: &str) -> String {
    let plain = wanted.replace(['/', '\\'], "_");
    let (stem, ending) = match plain.rsplit_once('.') {
        Some((stem, ending)) if !stem.is_empty() => (stem.to_owned(), format!(".{ending}")),
        _ => (plain.clone(), String::new()),
    };
    let mut name = plain;
    let mut count = 2;
    while !used.insert(name.to_lowercase()) {
        name = format!("{stem} ({count}){ending}");
        count += 1;
    }
    name
}

fn numbers(short: &[u16], long: &[u32]) -> Vec<u8> {
    let short = short.iter().flat_map(|one| one.to_le_bytes());
    short
        .chain(long.iter().flat_map(|one| one.to_le_bytes()))
        .collect()
}

fn small(length: usize) -> Result<u16> {
    u16::try_from(length).map_err(|error| Error::internal(error.to_string()))
}

fn head(one: &Packed) -> Result<Vec<u8>> {
    let mut head = b"PK\x03\x04".to_vec();
    let about = [VERSION, IN_UTF8, 0, 0, FIRST_OF_1980];
    head.extend(numbers(&about, &[one.check, one.size, one.size]));
    head.extend(numbers(&[small(one.name.len())?, 0], &[]));
    head.extend(one.name.as_bytes());
    Ok(head)
}

fn listed(one: &Packed) -> Result<Vec<u8>> {
    let mut line = b"PK\x01\x02".to_vec();
    let about = [VERSION, VERSION, IN_UTF8, 0, 0, FIRST_OF_1980];
    line.extend(numbers(&about, &[one.check, one.size, one.size]));
    line.extend(numbers(
        &[small(one.name.len())?, 0, 0, 0, 0],
        &[0, one.start],
    ));
    line.extend(one.name.as_bytes());
    Ok(line)
}

fn end(count: usize, size: usize, start: u32) -> Result<Vec<u8>> {
    let count = small(count)?;
    let size = u32::try_from(size).map_err(|error| Error::internal(error.to_string()))?;
    let mut end = b"PK\x05\x06".to_vec();
    end.extend(numbers(&[0, 0, count, count], &[size, start]));
    end.extend(numbers(&[0], &[]));
    Ok(end)
}

fn filled(upload: &mut Upload, files: &[Blob]) -> Result<()> {
    let table = table();
    let mut used = HashSet::new();
    let mut packed = Vec::new();
    let mut start = 0_u32;
    for file in files {
        let one = Packed {
            name: named(&mut used, &file.name),
            check: check_of(&table, file)?,
            size: u32::try_from(file.size).map_err(|error| Error::internal(error.to_string()))?,
            start,
        };
        let head = head(&one)?;
        start += one.size + u32::from(small(head.len())?);
        upload.write(&head)?;
        read(file, |bytes| upload.write(bytes))?;
        packed.push(one);
    }
    upload.write(&closing(&packed, start)?)
}

fn closing(packed: &[Packed], start: u32) -> Result<Vec<u8>> {
    let mut lines = Vec::new();
    for one in packed {
        lines.extend(listed(one)?);
    }
    let end = end(packed.len(), lines.len(), start)?;
    lines.extend(end);
    Ok(lines)
}

pub fn bytes(parts: &[(&str, String)]) -> Result<Vec<u8>> {
    let table = table();
    let mut out = Vec::new();
    let mut packed = Vec::new();
    let sized =
        |length: usize| u32::try_from(length).map_err(|error| Error::internal(error.to_string()));
    for (name, text) in parts {
        let one = Packed {
            name: (*name).to_owned(),
            check: !summed(&table, u32::MAX, text.as_bytes()),
            size: sized(text.len())?,
            start: sized(out.len())?,
        };
        out.extend(head(&one)?);
        out.extend(text.as_bytes());
        packed.push(one);
    }
    let start = sized(out.len())?;
    out.extend(closing(&packed, start)?);
    Ok(out)
}

pub fn fits(files: &[Blob]) -> bool {
    files.iter().map(|file| file.size).sum::<u64>() <= MOST
}

pub fn of(name: &str, files: &[Blob]) -> Result<Blob> {
    let mut upload = blobs::create(name, "application/zip")?;
    filled(&mut upload, files)?;
    upload.finish()
}
