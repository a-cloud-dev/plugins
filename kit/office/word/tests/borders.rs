use std::error::Error;
use std::path::Path;

use wordcraft_engine::doc::props::{Border, Borders, NumRef};
use wordcraft_engine::doc::{Block, Blocks, ParaProps, StyleSheet};
use wordcraft_engine::io::open_bytes;

type Outcome = Result<(), Box<dyn Error>>;

struct Chance(u64);

impl Chance {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(end.max(1)).unwrap_or(1)).unwrap_or(0)
    }

    fn borders(&mut self) -> Option<Borders> {
        let side = Border::single(1.0);
        match self.below(5) {
            0 | 1 => None,
            2 => Some(Borders::default()),
            3 => Some(Borders::all(side)),
            _ => Some(Borders {
                top: Some(side),
                ..Borders::default()
            }),
        }
    }
}

#[derive(Clone, Default)]
struct Held {
    paragraphs: Vec<ParaProps>,
    styles: StyleSheet,
    table: Option<ParaProps>,
}

fn gather(blocks: &Blocks, found: &mut Vec<ParaProps>) {
    for block in blocks {
        match &**block {
            Block::Para(paragraph) => found.push(paragraph.props.clone()),
            Block::Table(table) => {
                for cell in table.rows.iter().flat_map(|row| &row.cells) {
                    gather(&cell.blocks, found);
                }
            }
        }
    }
}

fn read(path: &Path) -> Result<Held, Box<dyn Error>> {
    let doc = open_bytes("held.docx", &std::fs::read(path)?)?;
    let mut paragraphs = Vec::new();
    gather(&doc.body, &mut paragraphs);
    Ok(Held {
        paragraphs,
        styles: StyleSheet::clone(&doc.styles),
        table: None,
    })
}

fn files() -> Result<Vec<Held>, Box<dyn Error>> {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    for folder in ["../samples/word", "../../../plugins/office/templates"] {
        for entry in std::fs::read_dir(here.join(folder))? {
            let path = entry?.path();
            if path.extension().is_some_and(|kind| kind == "docx") {
                found.push(read(&path)?);
            }
        }
    }
    Ok(found)
}

impl Held {
    fn fully(&self, a: &ParaProps, b: &ParaProps) -> bool {
        let resolved = |props| self.styles.resolve_para_in(props, self.table.as_ref());
        let (a, b) = (resolved(a), resolved(b));
        a.borders.is_some()
            && a.borders == b.borders
            && a.indent_left == b.indent_left
            && a.indent_right == b.indent_right
    }

    fn compared(&self) -> usize {
        let pairs = self.paragraphs.windows(2);
        pairs
            .filter(|pair| {
                let quick = self
                    .styles
                    .share_borders([&pair[0], &pair[1]], self.table.as_ref());
                assert_eq!(quick, self.fully(&pair[0], &pair[1]), "{pair:?}");
                quick
            })
            .count()
    }

    fn change(&mut self, chance: &mut Chance) {
        let at = chance.below(self.paragraphs.len());
        let style = chance.below(self.styles.styles.len());
        let name = self.styles.styles[style].id.clone();
        match chance.below(9) {
            0 | 1 => self.paragraphs[at].borders = chance.borders(),
            2 => self.styles.styles[style].para.borders = chance.borders(),
            3 => self.paragraphs[at].style = Some(name),
            4 => self.paragraphs[at].style = Some("not there".into()),
            5 => {
                let other = chance.below(self.styles.styles.len());
                self.styles.styles[other].based_on = Some(name);
            }
            6 => self.styles.default_para.borders = chance.borders(),
            7 => {
                self.table = (chance.below(2) == 0).then(|| ParaProps {
                    borders: chance.borders(),
                    ..ParaProps::default()
                });
            }
            _ => {
                self.paragraphs[at].numbering = Some(NumRef { num: 1, level: 0 });
                self.paragraphs[at].indent_left = Some(18.0);
            }
        }
    }
}

#[test]
fn whether_neighbours_share_a_border_is_answered_as_with_all_formatting_worked_out() -> Outcome {
    let files = files()?;
    assert!(files.len() > 10);
    for held in &files {
        held.compared();
    }
    Ok(())
}

#[test]
fn it_stays_so_while_borders_come_and_go_in_paragraphs_styles_defaults_and_tables() -> Outcome {
    let mut chance = Chance(0x5eed_cafe_f00d);
    let mut shared = 0;
    for held in files()?.iter().filter(|held| held.paragraphs.len() > 1) {
        let mut held = held.clone();
        for _ in 0..200 {
            held.change(&mut chance);
            shared += held.compared();
        }
    }
    assert!(shared > 1000, "{shared}");
    Ok(())
}
