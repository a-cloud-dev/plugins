use acloud::prelude::*;

const VERSION: u16 = 20;
const IN_UTF8: u16 = 0x0800;
const FIRST_OF_1980: u16 = 0x0021;

fn short(out: &mut Vec<u8>, numbers: &[u16]) {
    for number in numbers {
        out.extend(number.to_le_bytes());
    }
}

fn long(out: &mut Vec<u8>, numbers: &[u32]) {
    for number in numbers {
        out.extend(number.to_le_bytes());
    }
}

pub fn of(parts: &[(&str, &str)]) -> std::result::Result<Vec<u8>, std::num::TryFromIntError> {
    let mut out = Vec::new();
    let mut index = Vec::new();
    for (name, content) in parts {
        let start = u32::try_from(out.len())?;
        let size = u32::try_from(content.len())?;
        let check = crc32fast::hash(content.as_bytes());
        let mut facts = Vec::new();
        short(&mut facts, &[VERSION, IN_UTF8, 0, 0, FIRST_OF_1980]);
        long(&mut facts, &[check, size, size]);
        short(&mut facts, &[u16::try_from(name.len())?, 0]);
        long(&mut out, &[0x0403_4b50]);
        out.extend(&facts);
        out.extend(name.as_bytes());
        out.extend(content.as_bytes());
        long(&mut index, &[0x0201_4b50]);
        short(&mut index, &[VERSION]);
        index.extend(facts);
        short(&mut index, &[0, 0, 0]);
        long(&mut index, &[0, start]);
        index.extend(name.as_bytes());
    }
    let start = u32::try_from(out.len())?;
    let count = u16::try_from(parts.len())?;
    let size = u32::try_from(index.len())?;
    out.extend(index);
    long(&mut out, &[0x0605_4b50]);
    short(&mut out, &[0, 0, count, count]);
    long(&mut out, &[size, start]);
    short(&mut out, &[0]);
    Ok(out)
}

pub fn too_large(error: impl std::fmt::Display) -> Error {
    Error::internal(error.to_string())
}
