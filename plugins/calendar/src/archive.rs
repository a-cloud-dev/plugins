use acloud::{Error, Result};

const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const END: u32 = 0x0605_4b50;
const VERSION: u16 = 20;
const UTF8_NAMES: u16 = 0x0800;
const FIRST_DAY: u16 = 0x0021;
const POLYNOMIAL: u32 = 0xedb8_8320;

pub struct File {
    pub name: String,
    pub text: String,
}

const fn checksums() -> [u32; 256] {
    let mut table = [0; 256];
    let mut at = 0;
    while at < 256 {
        let mut value = at as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 == 1 {
                (value >> 1) ^ POLYNOMIAL
            } else {
                value >> 1
            };
            bit += 1;
        }
        table[at] = value;
        at += 1;
    }
    table
}

static CHECKSUMS: [u32; 256] = checksums();

fn checksum(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |sum, byte| {
        let [low, ..] = sum.to_le_bytes();
        (sum >> 8) ^ CHECKSUMS[usize::from(low ^ byte)]
    })
}

fn long(length: usize) -> Result<u32> {
    u32::try_from(length).map_err(|_| Error::invalid("the file is too large"))
}

fn short(length: usize) -> Result<u16> {
    u16::try_from(length).map_err(|_| Error::invalid("too many files or a name too long"))
}

fn shorts(out: &mut Vec<u8>, values: &[u16]) {
    values
        .iter()
        .for_each(|value| out.extend(value.to_le_bytes()));
}

fn longs(out: &mut Vec<u8>, values: &[u32]) {
    values
        .iter()
        .for_each(|value| out.extend(value.to_le_bytes()));
}

fn facts(out: &mut Vec<u8>, file: &File) -> Result<()> {
    let size = long(file.text.len())?;
    shorts(out, &[VERSION, UTF8_NAMES, 0, 0, FIRST_DAY]);
    longs(out, &[checksum(file.text.as_bytes()), size, size]);
    shorts(out, &[short(file.name.len())?, 0]);
    Ok(())
}

pub fn pack(files: &[File]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut index = Vec::new();
    for file in files {
        let place = long(out.len())?;
        longs(&mut out, &[LOCAL]);
        facts(&mut out, file)?;
        out.extend(file.name.as_bytes());
        out.extend(file.text.as_bytes());
        longs(&mut index, &[CENTRAL]);
        shorts(&mut index, &[VERSION]);
        facts(&mut index, file)?;
        shorts(&mut index, &[0, 0, 0]);
        longs(&mut index, &[0, place]);
        index.extend(file.name.as_bytes());
    }
    let (count, place) = (short(files.len())?, long(out.len())?);
    let size = long(index.len())?;
    out.extend(index);
    longs(&mut out, &[END]);
    shorts(&mut out, &[0, 0, count, count]);
    longs(&mut out, &[size, place]);
    shorts(&mut out, &[0]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checksum_is_the_one_everybody_uses() {
        assert_eq!(checksum(b"123456789"), 0xcbf4_3926);
        assert_eq!(checksum(b""), 0);
    }

    #[test]
    fn the_index_names_every_file_and_its_place() {
        let file = |name: &str| File {
            name: name.to_owned(),
            text: "BEGIN:VCALENDAR".to_owned(),
        };
        let packed = pack(&[file("Büro.ics"), file("Family.ics")]).unwrap();
        let end = &packed[packed.len() - 22..];
        let place = u32::from_le_bytes(end[16..20].try_into().unwrap()) as usize;
        assert_eq!(end[..4], END.to_le_bytes());
        assert_eq!(end[10..12], [2, 0]);
        assert_eq!(packed[place..place + 4], CENTRAL.to_le_bytes());
        assert_eq!(&packed[30..39], "Büro.ics".as_bytes());
        assert_eq!(place, 2 * 30 + 9 + 10 + 2 * 15);
    }
}
