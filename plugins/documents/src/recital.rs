use documents_engine::{Area, Line, Reader};

use crate::queue::Sure;
use crate::reading::{DOTS, Picture, Piece};

const DOUBT: u8 = 85;

struct Unread;

pub struct Recital {
    reader: Reader,
    picture: Picture,
    pub text: String,
    pub sure: Sure,
}

impl Recital {
    pub fn new(reader: Reader, picture: Picture) -> Self {
        Self {
            reader,
            picture,
            text: String::new(),
            sure: Sure::new(),
        }
    }

    pub fn read(&mut self, piece: &Piece) -> bool {
        let strip = self.picture.strip(piece.area);
        let Ok(first) = self.line(&strip) else {
            return false;
        };
        let is_doubtful = first.as_ref().is_some_and(|line| line.sureness < DOUBT);
        let second = if is_doubtful {
            self.line(&strip.larger()).ok().flatten()
        } else {
            None
        };
        let line = first
            .into_iter()
            .chain(second)
            .max_by_key(|line| line.sureness);
        let Some(line) = line.filter(|line| !line.text.trim().is_empty()) else {
            return true;
        };
        if !self.text.is_empty() {
            self.text.push(match piece {
                Piece {
                    starts_line: true, ..
                } => '\n',
                Piece { is_apart: true, .. } => '\t',
                _ => ' ',
            });
        }
        self.text.push_str(line.text.trim());
        let end = u32::try_from(self.text.len()).unwrap_or(u32::MAX);
        self.sure.push((end, line.sureness));
        true
    }

    fn line(&mut self, strip: &Picture) -> Result<Option<Line>, Unread> {
        let (width, height) = (strip.width, strip.height);
        if !self.reader.open(&strip.grey, width, height, DOTS) {
            return Err(Unread);
        }
        let line = self.reader.line(Area {
            left: 0,
            top: 0,
            width,
            height,
        });
        self.reader.close();
        Ok(line)
    }

    pub fn into_reader(self) -> (Reader, String, Sure) {
        (self.reader, self.text, self.sure)
    }
}
