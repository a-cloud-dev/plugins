use mail_parser::Encoding;
use mail_parser::decoders::charsets;
use mail_parser::decoders::html::html_to_text;

use super::scan::Part;

pub struct Decoder {
    encoding: Encoding,
    rest: Vec<u8>,
}

fn encoding_of(part: &Part) -> Encoding {
    match part.encoding.as_str() {
        "base64" => Encoding::Base64,
        "quoted-printable" => Encoding::QuotedPrintable,
        _ => Encoding::None,
    }
}

fn is_letter(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/')
}

impl Decoder {
    pub fn new(part: &Part) -> Self {
        Self {
            encoding: encoding_of(part),
            rest: Vec::new(),
        }
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Vec<u8> {
        match self.encoding {
            Encoding::None => bytes.to_vec(),
            Encoding::Base64 => {
                let letters = bytes.iter().copied().filter(|byte| is_letter(*byte));
                self.rest.extend(letters);
                self.decoded(self.rest.len() / 4 * 4)
            }
            Encoding::QuotedPrintable => {
                self.rest.extend_from_slice(bytes);
                let end = self.rest.iter().rposition(|byte| *byte == b'\n');
                self.decoded(end.map_or(0, |at| at + 1))
            }
        }
    }

    pub fn finish(&mut self) -> Vec<u8> {
        self.decoded(self.rest.len())
    }

    fn decoded(&mut self, end: usize) -> Vec<u8> {
        let ready: Vec<u8> = self.rest.drain(..end).collect();
        self.encoding.decode(&ready).into_owned()
    }
}

pub fn html_as_text(html: &str) -> String {
    html_to_text(html)
}

pub fn text_of(part: &Part, raw: &[u8]) -> String {
    let mut decoder = Decoder::new(part);
    let mut bytes = decoder.feed(raw);
    bytes.extend(decoder.finish());
    let charset = part.param("charset").unwrap_or("utf-8");
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => charsets::decode(charset.as_bytes(), &bytes).into_owned(),
    };
    text.replace("\r\n", "\n").replace('\0', "")
}
