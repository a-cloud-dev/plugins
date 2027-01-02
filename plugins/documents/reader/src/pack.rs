use std::collections::BTreeSet;
use std::io::{self, BufRead, Write};

use rawzip::{CompressionMethod, Crc32, DataDescriptorOutput, ZipArchiveWriter};

const LONGEST: usize = 180;

pub struct Pack<W> {
    archive: ZipArchiveWriter<W>,
}

fn failed(error: &rawzip::Error) -> io::Error {
    io::Error::other(error.to_string())
}

impl<W: Write> Pack<W> {
    pub fn new(to: W) -> Self {
        Self {
            archive: ZipArchiveWriter::new(to),
        }
    }

    pub fn put(&mut self, name: &str, content: &mut impl BufRead) -> io::Result<()> {
        self.put_known(name, content, None)
    }

    pub fn put_known(
        &mut self,
        name: &str,
        content: &mut (impl BufRead + ?Sized),
        sum: Option<u32>,
    ) -> io::Result<()> {
        let file = self.archive.new_file(name);
        let file = file.compression_method(CompressionMethod::STORE);
        let (mut entry, _) = file.start().map_err(|error| failed(&error))?;
        let (sum, size) = copied(content, &mut entry, sum)?;
        let end = DataDescriptorOutput::new(sum, size);
        entry.finish(end).map_err(|error| failed(&error))?;
        Ok(())
    }

    pub fn finish(self) -> io::Result<W> {
        self.archive.finish().map_err(|error| failed(&error))
    }
}

pub fn copied(
    from: &mut (impl BufRead + ?Sized),
    to: &mut impl Write,
    known: Option<u32>,
) -> io::Result<(u32, u64)> {
    let (mut sum, mut size) = (Crc32::new(), 0);
    loop {
        let part = from.fill_buf()?;
        let length = part.len();
        if length == 0 {
            return Ok((known.unwrap_or_else(|| sum.checksum()), size));
        }
        if known.is_none() {
            sum.update(part);
        }
        to.write_all(part)?;
        size += u64::try_from(length).unwrap_or_default();
        from.consume(length);
    }
}

fn clean(name: &str) -> String {
    let is_bad = |one: char| one.is_control() || r#"/\:*?"<>|"#.contains(one);
    let name: String = name
        .chars()
        .map(|one| if is_bad(one) { '_' } else { one })
        .collect();
    let name = name.trim_matches(|one: char| one == '.' || one.is_whitespace());
    if name.is_empty() {
        "_".to_owned()
    } else {
        name.to_owned()
    }
}

fn end_of(name: &str) -> usize {
    let end = name.rfind('.').filter(|at| *at > 0 && name.len() - at <= 6);
    end.unwrap_or(name.len())
}

pub fn named(name: &str, taken: &mut BTreeSet<String>) -> String {
    let name = clean(name);
    let (front, end) = name.split_at(end_of(&name));
    let front = &front[..front.floor_char_boundary(LONGEST)];
    let mut turn = 1;
    loop {
        let one = match turn {
            1 => format!("{front}{end}"),
            turn => format!("{front} ({turn}){end}"),
        };
        if taken.insert(one.to_lowercase()) {
            return one;
        }
        turn += 1;
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rawzip::ZipArchive;

    use super::{Pack, copied, named};

    #[test]
    fn names_are_safe_and_never_the_same() {
        let mut taken = BTreeSet::new();
        let mut name = |text: &str| named(text, &mut taken);
        assert_eq!(name("Rechnung.pdf"), "Rechnung.pdf");
        assert_eq!(name("rechnung.PDF"), "rechnung (2).PDF");
        assert_eq!(name("../../etc/pass:wd"), "_.._etc_pass_wd");
        assert_eq!(name(" .. "), "_");
        assert!(name(&"ä".repeat(400)).len() <= 181);
    }

    #[test]
    fn what_goes_in_comes_out() -> std::io::Result<()> {
        let mut pack = Pack::new(Vec::new());
        pack.put("Käse.txt", &mut "Süßmilch".as_bytes())?;
        pack.put("leer.txt", &mut "".as_bytes())?;
        let mut part = Vec::new();
        let (sum, size) = copied(&mut "Brot".as_bytes(), &mut part, None)?;
        assert_eq!((part.len(), size), (4, 4));
        pack.put_known("Brot.txt", &mut part.as_slice(), Some(sum))?;
        let bytes = pack.finish()?;
        let archive = ZipArchive::from_slice(&bytes).map_err(|error| super::failed(&error))?;
        let mut found = Vec::new();
        for entry in archive.entries() {
            let entry = entry.map_err(|error| super::failed(&error))?;
            let name = String::from_utf8_lossy(entry.file_path().as_ref()).into_owned();
            let held = archive.get_entry(entry.wayfinder());
            let held = held.map_err(|error| super::failed(&error))?;
            let sum = held.claim_verifier();
            assert_eq!(rawzip::crc32(held.data()), sum.crc);
            found.push((name, String::from_utf8_lossy(held.data()).into_owned()));
        }
        let wanted = [
            ("Käse.txt", "Süßmilch"),
            ("leer.txt", ""),
            ("Brot.txt", "Brot"),
        ];
        assert_eq!(found, wanted.map(|(name, text)| (name.into(), text.into())));
        Ok(())
    }
}
