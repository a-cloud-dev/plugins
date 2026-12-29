use documents_engine::{Area, Reader};

use crate::queue::Sure;
use crate::reading::{DOTS, Picture, Piece};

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
        if !self
            .reader
            .open(&strip.grey, strip.width, strip.height, DOTS)
        {
            return false;
        }
        let line = self.reader.line(Area {
            left: 0,
            top: 0,
            width: strip.width,
            height: strip.height,
        });
        self.reader.close();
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

    pub fn into_reader(self) -> (Reader, String, Sure) {
        (self.reader, self.text, self.sure)
    }
}
