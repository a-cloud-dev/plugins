use acloud::{Error, Result};

const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const END: u32 = 0x0605_4b50;
const VERSION: u16 = 20;
const UTF8_NAMES: u16 = 0x0800;
const FIRST_DAY: u16 = 0x0021;
const POLYNOMIAL: u32 = 0xedb8_8320;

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

#[acloud::data]
#[derive(Clone, Copy)]
pub struct Checksum(u32);

impl Default for Checksum {
    fn default() -> Self {
        Self(u32::MAX)
    }
}

impl Checksum {
    pub fn add(&mut self, bytes: &[u8]) {
        self.0 = bytes.iter().fold(self.0, |sum, byte| {
            let [low, ..] = sum.to_le_bytes();
            (sum >> 8) ^ CHECKSUMS[usize::from(low ^ byte)]
        });
    }

    pub const fn sum(&self) -> u32 {
        !self.0
    }
}

fn long(length: u64) -> Result<u32> {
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

#[derive(Default)]
pub struct Archive {
    index: Vec<u8>,
    place: u64,
    count: usize,
}

impl Archive {
    pub fn entry(&mut self, name: &str, checksum: u32, size: u64) -> Result<Vec<u8>> {
        let mut facts = Vec::new();
        let length = long(size)?;
        shorts(&mut facts, &[VERSION, UTF8_NAMES, 0, 0, FIRST_DAY]);
        longs(&mut facts, &[checksum, length, length]);
        shorts(&mut facts, &[short(name.len())?, 0]);

        let mut head = LOCAL.to_le_bytes().to_vec();
        head.extend(&facts);
        head.extend(name.as_bytes());

        longs(&mut self.index, &[CENTRAL]);
        shorts(&mut self.index, &[VERSION]);
        self.index.extend(facts);
        shorts(&mut self.index, &[0, 0, 0]);
        longs(&mut self.index, &[0, long(self.place)?]);
        self.index.extend(name.as_bytes());

        self.place += head.len() as u64 + size;
        self.count += 1;
        Ok(head)
    }

    pub fn close(self) -> Result<Vec<u8>> {
        let (count, place) = (short(self.count)?, long(self.place)?);
        let size = long(self.index.len() as u64)?;
        let mut out = self.index;
        longs(&mut out, &[END]);
        shorts(&mut out, &[0, 0, count, count]);
        longs(&mut out, &[size, place]);
        shorts(&mut out, &[0]);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checksum(bytes: &[u8]) -> u32 {
        let mut all = Checksum::default();
        bytes.chunks(4).for_each(|part| all.add(part));
        all.sum()
    }

    #[test]
    fn the_checksum_is_the_one_everybody_uses() {
        assert_eq!(checksum(b"123456789"), 0xcbf4_3926);
        assert_eq!(checksum(b""), 0);
    }

    #[test]
    fn the_index_names_every_file_and_its_place() {
        let text = b"BEGIN:VCALENDAR";
        let mut archive = Archive::default();
        let mut packed = Vec::new();
        for name in ["Büro.ics", "Family.ics"] {
            let head = archive.entry(name, checksum(text), text.len() as u64);
            packed.extend(head.unwrap());
            packed.extend(text);
        }
        packed.extend(archive.close().unwrap());
        let end = &packed[packed.len() - 22..];
        let place = u32::from_le_bytes(end[16..20].try_into().unwrap()) as usize;
        assert_eq!(end[..4], END.to_le_bytes());
        assert_eq!(end[10..12], [2, 0]);
        assert_eq!(packed[place..place + 4], CENTRAL.to_le_bytes());
        assert_eq!(&packed[30..39], "Büro.ics".as_bytes());
        assert_eq!(place, 2 * 30 + 9 + 10 + 2 * 15);
    }
}
