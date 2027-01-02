use documents_engine::{Area, Line, Reader};

use crate::queue::Sure;
use crate::reading::{DOTS, Picture, Piece};

const DOUBT: u8 = 85;
const TRIED: usize = 12;
const HEATS: usize = 4;
const FINALISTS: usize = 2;

struct Unread;

pub type Known = Vec<(Area, Option<Line>)>;

pub struct Recital<'a> {
    reader: &'a mut Reader,
    picture: &'a Picture,
    pub text: String,
    pub sure: Sure,
    known: Known,
}

impl<'a> Recital<'a> {
    pub fn new(reader: &'a mut Reader, picture: &'a Picture, known: Known) -> Self {
        Self {
            reader,
            picture,
            text: String::new(),
            sure: Sure::new(),
            known,
        }
    }

    pub fn read(&mut self, piece: &Piece) -> bool {
        let strip = self.picture.strip(piece.area);
        let known = self.known.iter().position(|(area, _)| *area == piece.area);
        let first = match known {
            Some(at) => self.known.swap_remove(at).1,
            None => match self.line(&strip) {
                Ok(first) => first,
                Err(Unread) => return false,
            },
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
        line(self.reader, strip)
    }
}

fn line(reader: &mut Reader, strip: &Picture) -> Result<Option<Line>, Unread> {
    let (width, height) = (strip.width, strip.height);
    if !reader.open(&strip.grey, width, height, DOTS) {
        return Err(Unread);
    }
    let line = reader.line(Area {
        left: 0,
        top: 0,
        width,
        height,
    });
    reader.close();
    Ok(line)
}

pub struct Trial<'a> {
    pieces: Vec<&'a Piece>,
    sums: Vec<usize>,
    read: Vec<Known>,
    left: Vec<usize>,
    at: (usize, usize),
}

impl<'a> Trial<'a> {
    pub fn new(pieces: &'a [Piece], languages: usize) -> Self {
        let mut longest: Vec<&Piece> = pieces.iter().collect();
        longest.sort_by_key(|piece| std::cmp::Reverse(piece.area.width));
        longest.truncate(if languages > 1 { TRIED } else { 0 });
        Self {
            pieces: longest,
            sums: vec![0; languages],
            read: vec![Vec::new(); languages],
            left: (0..languages).collect(),
            at: (0, 0),
        }
    }

    pub fn following(&mut self) -> Option<(usize, &'a Piece)> {
        if self.at.1 == self.left.len() {
            self.at = (self.at.0 + 1, 0);
            if self.at.0 == HEATS {
                let sums = &self.sums;
                self.left.sort_by_key(|at| std::cmp::Reverse(sums[*at]));
                self.left.truncate(FINALISTS);
            }
        }
        let piece = self.pieces.get(self.at.0)?;
        let language = *self.left.get(self.at.1)?;
        self.at.1 += 1;
        Some((language, piece))
    }

    pub fn note(&mut self, language: usize, piece: &Piece, line: Option<Line>) {
        let sureness = line.as_ref().map_or(0, |line| usize::from(line.sureness));
        self.sums[language] += sureness * piece.area.width;
        self.read[language].push((piece.area, line));
    }

    pub fn finished(mut self) -> (usize, Known) {
        let best = self
            .left
            .iter()
            .max_by_key(|at| (self.sums[**at], std::cmp::Reverse(**at)));
        let best = best.copied().unwrap_or_default();
        let known = self.read.get_mut(best).map(std::mem::take);
        (best, known.unwrap_or_default())
    }
}

pub fn tried(reader: &mut Reader, picture: &Picture, piece: &Piece) -> Option<Line> {
    line(reader, &picture.strip(piece.area)).ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieces(many: usize) -> Vec<Piece> {
        let piece = |width| Piece {
            area: Area {
                left: 0,
                top: 0,
                width,
                height: 20,
            },
            starts_line: true,
            is_apart: false,
        };
        (1..=many).map(piece).collect()
    }

    fn tried(pieces: &[Piece], sure: &[u8]) -> (usize, Vec<usize>) {
        let mut trial = Trial::new(pieces, sure.len());
        let mut asked = vec![0; sure.len()];
        while let Some((language, piece)) = trial.following() {
            asked[language] += 1;
            let line = Line {
                text: String::new(),
                sureness: sure[language],
            };
            trial.note(language, piece, Some(line));
        }
        let (best, known) = trial.finished();
        assert_eq!(known.len(), asked[best]);
        (best, asked)
    }

    #[test]
    fn the_two_surest_languages_are_tried_on_more_lines() {
        assert_eq!(
            tried(&pieces(40), &[70, 80, 95, 90]),
            (2, vec![4, 4, 12, 12])
        );
    }

    #[test]
    fn one_language_costs_nothing_and_the_first_wins_when_equal() {
        assert_eq!(tried(&pieces(40), &[70]), (0, vec![0]));
        assert_eq!(tried(&pieces(2), &[90, 90, 90]), (0, vec![2, 2, 2]));
        assert_eq!(tried(&[], &[90, 90]).0, 0);
    }
}
