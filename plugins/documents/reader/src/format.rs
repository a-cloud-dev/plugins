use acloud::prelude::*;

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Look {
    Pages,
    Picture,
    Words,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Picture,
    Office,
}

const PDF: &str = "application/pdf";
const FORMATS: &[(&str, Format, &str)] = &[
    ("pdf", Format::Pdf, PDF),
    ("jpg", Format::Picture, "image/jpeg"),
    ("jpeg", Format::Picture, "image/jpeg"),
    ("png", Format::Picture, "image/png"),
    ("tif", Format::Picture, "image/tiff"),
    ("tiff", Format::Picture, "image/tiff"),
    ("webp", Format::Picture, "image/webp"),
    (
        "docx",
        Format::Office,
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    ),
    (
        "xlsx",
        Format::Office,
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    ),
    (
        "pptx",
        Format::Office,
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    ),
    (
        "odt",
        Format::Office,
        "application/vnd.oasis.opendocument.text",
    ),
    (
        "ods",
        Format::Office,
        "application/vnd.oasis.opendocument.spreadsheet",
    ),
    (
        "odp",
        Format::Office,
        "application/vnd.oasis.opendocument.presentation",
    ),
];

fn ending(name: &str) -> Option<&str> {
    let at = name.rfind('.').filter(|at| *at > 0)?;
    Some(&name[at + 1..])
}

fn known(name: &str) -> Option<&'static (&'static str, Format, &'static str)> {
    let ending = ending(name)?;
    FORMATS
        .iter()
        .find(|(known, ..)| known.eq_ignore_ascii_case(ending))
}

#[must_use]
pub fn of(name: &str, media: &str) -> Option<Format> {
    let told = || FORMATS.iter().find(|(.., known)| *known == media);
    known(name).or_else(told).map(|(_, format, _)| *format)
}

#[must_use]
pub fn media(name: &str) -> &'static str {
    known(name).map_or(PDF, |(.., media)| media)
}

#[must_use]
pub fn look(name: &str) -> Look {
    match known(name) {
        Some(("tif" | "tiff", ..) | (_, Format::Office, _)) => Look::Words,
        Some((_, Format::Picture, _)) => Look::Picture,
        _ => Look::Pages,
    }
}

#[must_use]
pub fn parted(name: &str) -> (&str, &str) {
    match known(name).zip(name.rfind('.')) {
        Some((_, at)) => name.split_at(at),
        None => (name, ""),
    }
}

#[must_use]
pub fn of_content(head: &[u8]) -> Option<&'static str> {
    let starts = |sign: &[u8]| head.starts_with(sign);
    match () {
        () if head.windows(5).any(|part| part == b"%PDF-") => Some("pdf"),
        () if starts(b"\xFF\xD8\xFF") => Some("jpg"),
        () if starts(b"\x89PNG\r\n\x1A\n") => Some("png"),
        () if starts(b"II*\0") || starts(b"MM\0*") => Some("tif"),
        () if starts(b"RIFF") && head.get(8..12) == Some(b"WEBP") => Some("webp"),
        () if starts(b"PK\x03\x04") || starts(b"\xD0\xCF\x11\xE0") => Some("office"),
        () => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Format, media, of, of_content, parted};

    #[test]
    fn a_file_is_known_by_its_ending_or_its_media() {
        assert_eq!(of("Scan.PDF", ""), Some(Format::Pdf));
        assert_eq!(of("Beleg.JPeG", ""), Some(Format::Picture));
        assert_eq!(of("Liste.xlsx", ""), Some(Format::Office));
        assert_eq!(of("Beleg", "image/png"), Some(Format::Picture));
        assert_eq!(of("song.mp3", "audio/mpeg"), None);
        assert_eq!(of(".pdf", ""), None);
        assert_eq!(media("Beleg.tif"), "image/tiff");
        assert_eq!(parted("Nr. 12.docx"), ("Nr. 12", ".docx"));
        assert_eq!(parted("Nr. 12"), ("Nr. 12", ""));
    }

    #[test]
    fn a_file_is_told_by_its_first_bytes() {
        assert_eq!(of_content(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(of_content(b"\n%PDF-1.7"), Some("pdf"));
        assert_eq!(of_content(b"hello"), None);
    }
}
