#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Merge {
    Alone,
    Starts,
    GoesOn,
}

pub struct Cell {
    pub at: usize,
    pub width: usize,
    pub merge: Merge,
    pub inside: String,
}

#[derive(Default)]
pub struct Table {
    rows: Vec<(bool, Vec<Cell>)>,
}

impl Table {
    pub fn row(&mut self) {
        self.rows.push((false, Vec::new()));
    }

    pub fn is_head(&mut self) {
        if let Some(row) = self.rows.last_mut() {
            row.0 = true;
        }
    }

    pub fn cell(&mut self) {
        if let Some((_, row)) = self.rows.last_mut() {
            row.push(Cell {
                at: row.last().map_or(0, |cell| cell.at + cell.width),
                width: 1,
                merge: Merge::Alone,
                inside: String::new(),
            });
        }
    }

    pub fn last(&mut self) -> Option<&mut Cell> {
        self.rows.last_mut()?.1.last_mut()
    }

    fn height(&self, row: usize, cell: &Cell) -> usize {
        if cell.merge != Merge::Starts {
            return 1;
        }
        let below = self.rows.iter().skip(row + 1);
        let goes_on = |cells: &[Cell]| {
            let mut same = cells.iter().filter(|one| one.at == cell.at);
            same.any(|one| one.merge == Merge::GoesOn)
        };
        1 + below.take_while(|(_, cells)| goes_on(cells)).count()
    }

    pub fn finish(self) -> String {
        let mut out = "<table>".to_owned();
        for (at, (is_head, cells)) in self.rows.iter().enumerate() {
            let tag = if *is_head { "th" } else { "td" };
            out.push_str("<tr>");
            for cell in cells.iter().filter(|cell| cell.merge != Merge::GoesOn) {
                let (width, height) = (cell.width, self.height(at, cell));
                out.push_str(&format!(
                    "<{tag} colspan=\"{width}\" rowspan=\"{height}\">{}</{tag}>",
                    cell.inside
                ));
            }
            out.push_str("</tr>");
        }
        out + "</table>"
    }
}
