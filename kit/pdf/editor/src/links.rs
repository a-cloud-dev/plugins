use crate::desk::Desk;
use crate::letters::{Letter, around, carried, fits, letters, seen, stretches, underlined};
use crate::spread::together;
use pdfcraft_engine::{BlockStyle, Edit, LinkAction, LinkItem};

const SAME: f64 = 0.3;

pub(crate) type Place = (usize, usize, String);

pub(crate) struct Followed {
    link: LinkItem,
    marks: Vec<bool>,
    first: Letter,
}

pub(crate) fn marked(edit: Edit, marks: &[bool]) -> Edit {
    match edit {
        Edit::Batch { label, mut edits } => {
            if let Some(last) = edits.pop() {
                edits.push(marked(last, marks));
            }
            Edit::Batch { label, edits }
        }
        Edit::EditTextBlock {
            page,
            block,
            text,
            style,
        } if marks.contains(&true) => {
            let ranges = underlined(&style.ranges, &stretches(&text, marks), text.len());
            Edit::EditTextBlock {
                page,
                block,
                text,
                style: BlockStyle { ranges, ..style },
            }
        }
        other => other,
    }
}

fn boxes(followed: &Followed, all: &[Letter]) -> Vec<[f64; 4]> {
    let [_, low, _, high] = followed.link.rect;
    let was = followed.first;
    let mut rows: Vec<Vec<Letter>> = Vec::new();
    for letter in all.iter().zip(&followed.marks).filter(|(_, is)| **is) {
        let letter = *letter.0;
        let own = rows.last_mut().filter(|row| {
            let near = |held: &Letter| (held.level - letter.level).abs() < held.tall * 0.5;
            row.last().is_some_and(near)
        });
        match own {
            Some(row) => row.push(letter),
            None => rows.push(vec![letter]),
        }
    }
    let boxed = |row: &Vec<Letter>| {
        let (first, last) = (row.first()?, row.last()?);
        let grown = first.tall / was.tall.max(1e-6);
        Some([
            first.left,
            first.level + (low - was.level) * grown,
            last.right,
            first.level + (high - was.level) * grown,
        ])
    };
    rows.iter().filter_map(boxed).collect()
}

impl Desk {
    pub(crate) fn linked(&self, (page, block, text): &Place) -> Result<Vec<Followed>, String> {
        let document = self.document()?;
        let blocks = document.text_blocks(*page);
        let held = blocks.get(*block).filter(|held| held.rotation.abs() < 0.5);
        let Some((held, all)) =
            held.and_then(|held| Some((held, letters(held, &document.text_lines(*page))?)))
        else {
            return Ok(Vec::new());
        };
        let links = document.links().iter().filter(|link| link.page == *page);
        let followed = links.filter_map(|link| {
            let [left, low, right, high] = link.rect;
            let inside = |letter: &Letter| {
                let level = letter.level + letter.tall * 0.25;
                (left..right).contains(&letter.middle()) && (low..high).contains(&level)
            };
            let marks: Vec<bool> = all.iter().map(inside).collect();
            let first = *all.iter().zip(&marks).find(|(_, is)| **is)?.0;
            let flat = high - low < first.tall * 2.0;
            (flat && fits(left, right, &all, &marks)).then(|| Followed {
                link: link.clone(),
                marks: carried(&held.editor_text, text, &marks),
                first,
            })
        });
        Ok(followed.collect())
    }

    fn moves(&self, place: &Place, links: &[Followed]) -> Result<Vec<Edit>, String> {
        let (page, block, text) = place;
        let document = self.document()?;
        let blocks = document.text_blocks(*page);
        let wanted = seen(text);
        let same = blocks
            .iter()
            .enumerate()
            .filter(|(_, held)| seen(&held.editor_text) == wanted);
        let near = same.min_by_key(|(at, _)| at.abs_diff(*block));
        let lines = document.text_lines(*page);
        let all = match near.and_then(|(_, held)| letters(held, &lines)) {
            Some(all) => all,
            None if wanted.is_empty() => Vec::new(),
            None => return Ok(Vec::new()),
        };
        let (mut set, mut gone, mut added) = (Vec::new(), Vec::new(), Vec::new());
        for followed in links {
            let link = &followed.link;
            let mut rows = boxes(followed, &all);
            if matches!(link.action, LinkAction::Other(_)) {
                rows = around(&rows).into_iter().collect();
            }
            let Some((first, more)) = rows.split_first() else {
                gone.push(link.index);
                continue;
            };
            let stays = first
                .iter()
                .zip(link.rect)
                .all(|(a, b)| (a - b).abs() < SAME);
            if !stays {
                set.push(Edit::SetLink {
                    page: *page,
                    index: link.index,
                    rect: Some(*first),
                    action: None,
                    style: None,
                });
            }
            added.extend(more.iter().map(|rect| Edit::AddLink {
                page: *page,
                rect: *rect,
                action: link.action.clone(),
                style: link.style,
            }));
        }
        gone.sort_unstable_by(|a, b| b.cmp(a));
        set.extend(
            gone.into_iter()
                .map(|index| Edit::DeleteLink { page: *page, index }),
        );
        set.extend(added);
        Ok(set)
    }

    pub(crate) fn follow(&mut self, place: &Place, links: Vec<Followed>) -> Result<(), String> {
        let last = self.last.clone();
        let moves = self.moves(place, &links)?;
        let Some(last) = last.filter(|_| !moves.is_empty()) else {
            return Ok(());
        };
        self.back()?;
        let all = std::iter::once(last.clone()).chain(moves).collect();
        self.apply(together(all)).or_else(|_| self.apply(last))
    }
}
