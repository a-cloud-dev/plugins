use std::collections::BTreeSet;
use std::io::{self, BufRead, Write};

use rawzip::{CompressionMethod, ZipArchiveWriter};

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
        let file = self.archive.new_file(name);
        let file = file.compression_method(CompressionMethod::STORE);
        let (mut entry, config) = file.start().map_err(|error| failed(&error))?;
        let mut writer = config.wrap(&mut entry);
        loop {
            let part = content.fill_buf()?;
            let length = part.len();
            if length == 0 {
                break;
            }
            writer.write_all(part)?;
            content.consume(length);
        }
        let (_, end) = writer.finish().map_err(|error| failed(&error))?;
        entry.finish(end).map_err(|error| failed(&error))?;
        Ok(())
    }

    pub fn finish(self) -> io::Result<W> {
        self.archive.finish().map_err(|error| failed(&error))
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

    use super::{Pack, named};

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
        let bytes = pack.finish()?;
        let archive = ZipArchive::from_slice(&bytes).map_err(|error| super::failed(&error))?;
        let mut found = Vec::new();
        for entry in archive.entries() {
            let entry = entry.map_err(|error| super::failed(&error))?;
            let name = String::from_utf8_lossy(entry.file_path().as_ref()).into_owned();
            let held = archive.get_entry(entry.wayfinder());
            let held = held.map_err(|error| super::failed(&error))?;
            found.push((name, String::from_utf8_lossy(held.data()).into_owned()));
        }
        let wanted = [("Käse.txt", "Süßmilch"), ("leer.txt", "")];
        assert_eq!(found, wanted.map(|(name, text)| (name.into(), text.into())));
        Ok(())
    }
}
