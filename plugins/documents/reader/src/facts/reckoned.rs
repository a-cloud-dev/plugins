use super::amounts::read;
use super::lines::Line;

const LOOKED_BACK: usize = 24;
const MOST: usize = 400;

struct Sum {
    cents: i64,
    line: usize,
    at: usize,
}

#[derive(Default)]
pub struct Reckoned {
    cents: Option<i64>,
    pub last: Option<(usize, usize)>,
}

fn sums(lines: &[Line<'_>]) -> Vec<Sum> {
    let of_line = |(line, text): (usize, &Line<'_>)| {
        let found = (0..text.tokens.len()).filter_map(|at| {
            let cents = read(text, at)?.cents;
            (cents != 0).then_some(Sum { cents, line, at })
        });
        found.collect::<Vec<_>>()
    };
    let all = lines.iter().enumerate().flat_map(of_line);
    all.take(MOST).collect()
}

fn is_result(before: &[Sum], wanted: i64) -> bool {
    let mut whole = 0;
    let mut lines = 0;
    let mut last = usize::MAX;
    for sum in before.iter().rev() {
        whole += sum.cents;
        lines += usize::from(sum.line != last);
        last = sum.line;
        if whole == wanted && lines > 1 {
            return true;
        }
    }
    let Some(base) = before.iter().rev().find(|sum| sum.cents.abs() > 100) else {
        return false;
    };
    before.iter().any(|one| {
        one.line != base.line
            && one.cents.abs() != wanted.abs()
            && (one.cents - base.cents.abs() == wanted || one.cents + base.cents == wanted)
    })
}

impl Reckoned {
    pub fn of(lines: &[Line<'_>]) -> Self {
        let sums = sums(lines);
        let mut found = Self::default();
        for (number, sum) in sums.iter().enumerate() {
            let before = &sums[number.saturating_sub(LOOKED_BACK)..number];
            let before: Vec<Sum> = before
                .iter()
                .filter(|one| one.line != sum.line)
                .map(|one| Sum { ..*one })
                .collect();
            if sum.cents >= 100 && is_result(&before, sum.cents) {
                found = Self {
                    cents: Some(sum.cents),
                    last: Some((sum.line, sum.at)),
                };
            }
        }
        found
    }

    pub fn is_last(&self, cents: i64) -> bool {
        self.cents == Some(cents.abs())
    }
}
