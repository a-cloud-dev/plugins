use super::{DOTS, PAPER, Picture};

const AROUND: usize = DOTS / 5;
const SOFT: usize = 2;
const WEIGHTS: [u32; 5] = [1, 2, 3, 2, 1];
const DARKEST: u32 = 51;
const TILE: usize = 24;
const GRAINY: f64 = 0.02;
const BLOCK: usize = 8;
const BAR_WIDE: usize = 12;
const BAR_HIGH: usize = 2;

pub fn soft(picture: &mut Picture) -> Option<Vec<u8>> {
    turn_bars(picture);
    (grain(picture) >= GRAINY).then(|| softened(picture))
}

pub fn lit(picture: Picture, soft: Vec<u8>) -> Picture {
    let sum: u64 = picture.grey.iter().map(|grey| u64::from(*grey)).sum();
    let mean = u32::try_from(sum / picture.grey.len() as u64).unwrap_or_default();
    let dim = (mean / 2).max(1);
    let paper = u32::from(PAPER);
    let mut grey = soft;
    Around::of(&picture, AROUND).each(|at, around| {
        let light = u32::from(grey[at]) * paper / around.max(dim);
        let light = light.saturating_sub(DARKEST) * paper / (paper - DARKEST);
        grey[at] = light.min(paper) as u8;
    });
    Picture { grey, ..picture }
}

pub struct Around<'a> {
    picture: &'a Picture,
    reach: usize,
}

impl<'a> Around<'a> {
    pub fn of(picture: &'a Picture, reach: usize) -> Self {
        Self { picture, reach }
    }

    pub fn each(&self, mut tell: impl FnMut(usize, u32)) {
        let Picture {
            grey,
            width,
            height,
        } = self.picture;
        let (width, height, reach) = (*width, *height, self.reach);
        let row = |y: usize| &grey[y * width..(y + 1) * width];
        let mut columns = vec![0_u32; width];
        for y in 0..reach.min(height) {
            add(&mut columns, row(y));
        }
        for y in 0..height {
            if y + reach < height {
                add(&mut columns, row(y + reach));
            }
            if y > reach {
                take(&mut columns, row(y - reach - 1));
            }
            let high = (y + reach).min(height - 1) + 1 - y.saturating_sub(reach);
            let mut sum: u32 = columns[..reach.min(width)].iter().sum();
            for x in 0..width {
                if x + reach < width {
                    sum += columns[x + reach];
                }
                if x > reach {
                    sum -= columns[x - reach - 1];
                }
                let wide = (x + reach).min(width - 1) + 1 - x.saturating_sub(reach);
                tell(y * width + x, sum / (wide * high) as u32);
            }
        }
    }
}

fn add(columns: &mut [u32], row: &[u8]) {
    for (sum, grey) in columns.iter_mut().zip(row) {
        *sum += u32::from(*grey);
    }
}

fn take(columns: &mut [u32], row: &[u8]) {
    for (sum, grey) in columns.iter_mut().zip(row) {
        *sum -= u32::from(*grey);
    }
}

fn softened(picture: &Picture) -> Vec<u8> {
    let (width, height) = (picture.width, picture.height);
    let whole: u32 = WEIGHTS.iter().sum::<u32>().pow(2);
    let mut out = Vec::with_capacity(picture.grey.len());
    let mut row = vec![0_u32; width + SOFT * 2];
    for y in 0..height {
        row.fill(0);
        for (at, weight) in WEIGHTS.iter().enumerate() {
            let from = (y + at).saturating_sub(SOFT).min(height - 1);
            let grey = &picture.grey[from * width..(from + 1) * width];
            for (sum, grey) in row[SOFT..].iter_mut().zip(grey) {
                *sum += weight * u32::from(*grey);
            }
        }
        let (first, last) = (row[SOFT], row[width + SOFT - 1]);
        row[..SOFT].fill(first);
        row[width + SOFT..].fill(last);
        out.extend(row.windows(WEIGHTS.len()).map(|near| {
            let sum = near[0] + near[4] + 2 * (near[1] + near[3]) + 3 * near[2];
            (sum / whole) as u8
        }));
    }
    out
}

fn spread(picture: &Picture, left: usize, top: usize) -> f64 {
    let (mut sum, mut squares) = (0_u64, 0_u64);
    for y in top..top + TILE {
        for grey in &picture.grey[y * picture.width + left..y * picture.width + left + TILE] {
            sum += u64::from(*grey);
            squares += u64::from(*grey).pow(2);
        }
    }
    let many = (TILE * TILE) as f64;
    let mean = sum as f64 / many;
    if mean == 0.0 {
        return 0.0;
    }
    (squares as f64 / many - mean * mean).max(0.0).sqrt() / mean
}

fn grain(picture: &Picture) -> f64 {
    let mut all = Vec::new();
    for top in (TILE..picture.height.saturating_sub(TILE)).step_by(TILE * 4) {
        for left in (TILE..picture.width.saturating_sub(TILE)).step_by(TILE * 4) {
            all.push(spread(picture, left, top));
        }
    }
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 4).copied().unwrap_or_default()
}

struct Blocks {
    dark: Vec<bool>,
    across: usize,
}

fn blocks(picture: &Picture) -> Blocks {
    let (across, down) = (picture.width / BLOCK, picture.height / BLOCK);
    let mut means = Vec::with_capacity(across * down);
    for y in 0..down {
        for x in 0..across {
            let sum: u32 = (0..BLOCK)
                .flat_map(|low| {
                    let from = (y * BLOCK + low) * picture.width + x * BLOCK;
                    &picture.grey[from..from + BLOCK]
                })
                .map(|grey| u32::from(*grey))
                .sum();
            means.push(sum / (BLOCK * BLOCK) as u32);
        }
    }
    let mut sorted = means.clone();
    sorted.sort_unstable();
    let paper = sorted
        .get(sorted.len() * 3 / 4)
        .copied()
        .unwrap_or_default();
    Blocks {
        dark: means.iter().map(|mean| mean * 5 < paper * 3).collect(),
        across,
    }
}

fn turn_bars(picture: &mut Picture) {
    let Blocks { mut dark, across } = blocks(picture);
    for from in 0..dark.len() {
        if !dark[from] {
            continue;
        }
        let wide = dark[from..from - from % across + across]
            .iter()
            .take_while(|dark| **dark)
            .count();
        let is_row = |row: usize| {
            let row = &dark[from + row * across..from + row * across + wide];
            row.iter().filter(|dark| **dark).count() * 5 >= wide * 3
        };
        let rows = (dark.len() - from).div_ceil(across);
        let high = (1..rows)
            .take_while(|row| from + row * across + wide <= dark.len() && is_row(*row))
            .count()
            + 1;
        for row in 0..high {
            dark[from + row * across..from + row * across + wide].fill(false);
        }
        if wide >= BAR_WIDE && high >= BAR_HIGH {
            turn(picture, (from % across, from / across), (wide, high));
        }
    }
}

fn turn(picture: &mut Picture, (left, top): (usize, usize), (wide, high): (usize, usize)) {
    let middle = {
        let mut all: Vec<u8> = (top * BLOCK..(top + high) * BLOCK)
            .step_by(3)
            .flat_map(|y| {
                let from = y * picture.width;
                picture.grey[from + left * BLOCK..from + (left + wide) * BLOCK]
                    .iter()
                    .step_by(3)
            })
            .copied()
            .collect();
        let middle = all.len() / 2;
        *all.select_nth_unstable(middle).1
    };
    let edge = BLOCK - 1;
    let bottom = ((top + high) * BLOCK + edge).min(picture.height);
    let right = ((left + wide) * BLOCK + edge).min(picture.width);
    for y in (top * BLOCK).saturating_sub(edge)..bottom {
        let row = y * picture.width;
        let from = row + (left * BLOCK).saturating_sub(edge);
        for grey in &mut picture.grey[from..row + right] {
            *grey = PAPER - grey.abs_diff(middle);
        }
    }
}
