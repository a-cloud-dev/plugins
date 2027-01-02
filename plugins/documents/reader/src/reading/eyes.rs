use super::Picture;

const CELL: usize = 32;
const LEAST_DIFFERENCE: u8 = 40;
const MOST_EYES: usize = 48;
const MOST_SEEN: usize = 4_000;
const SMALLEST: f64 = 1.7;
const LONGEST: f64 = 9.0;
const UNEVEN: f64 = 1.5;
const PARTS: [f64; 5] = [1.0, 1.0, 3.0, 1.0, 1.0];

pub struct Calm {
    grey: Vec<u8>,
    width: usize,
    height: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub at: (f64, f64),
    pub size: f64,
    seen: u32,
}

pub struct Seen {
    pub calm: Calm,
    limits: Vec<u8>,
}

fn lying(row: &[u8], to: &mut [u16]) {
    let last = row.len() - 1;
    for (x, to) in to.iter_mut().enumerate() {
        let (left, right) = (row[x.saturating_sub(1)], row[(x + 1).min(last)]);
        *to = u16::from(left) + u16::from(row[x]) * 2 + u16::from(right);
    }
}

impl Calm {
    fn of(picture: &Picture) -> Self {
        let (width, height) = (picture.width, picture.height);
        let row = |y: usize| &picture.grey[y * width..(y + 1) * width];
        let mut rows = [vec![0; width], vec![0; width], vec![0; width]];
        lying(row(0), &mut rows[1]);
        lying(row(0), &mut rows[2]);
        let mut grey = vec![0; width * height];
        for (y, to) in grey.chunks_exact_mut(width).enumerate() {
            rows.rotate_left(1);
            lying(row((y + 1).min(height - 1)), &mut rows[2]);
            for (x, to) in to.iter_mut().enumerate() {
                let sum = rows[0][x] + rows[1][x] * 2 + rows[2][x];
                *to = (sum / 16) as u8;
            }
        }
        Self {
            grey,
            width,
            height,
        }
    }

    fn cells(&self) -> (usize, usize) {
        (self.width.div_ceil(CELL), self.height.div_ceil(CELL))
    }

    fn ends(&self) -> Vec<(u8, u8)> {
        let (across, down) = self.cells();
        let mut ends = vec![(u8::MAX, 0); across * down];
        for (y, row) in self.grey.chunks_exact(self.width).enumerate() {
            for (x, part) in row.chunks(CELL).enumerate() {
                let end = &mut ends[y / CELL * across + x];
                for one in part {
                    *end = (end.0.min(*one), end.1.max(*one));
                }
            }
        }
        ends
    }

    fn limits(&self) -> Vec<u8> {
        let (across, down) = self.cells();
        let ends = self.ends();
        let limit = |at: usize| {
            let (x, y) = (at % across, at / across);
            let rows = y.saturating_sub(1)..(y + 2).min(down);
            let near = rows.flat_map(|y| {
                &ends[y * across + x.saturating_sub(1)..y * across + (x + 2).min(across)]
            });
            let (low, high) = near.fold((u8::MAX, 0), |all: (u8, u8), one| {
                (all.0.min(one.0), all.1.max(one.1))
            });
            if high.saturating_sub(low) < LEAST_DIFFERENCE {
                0
            } else {
                low / 2 + high / 2
            }
        };
        (0..across * down).map(limit).collect()
    }

    pub fn at(&self, (x, y): (f64, f64)) -> Option<f64> {
        let (x, y) = (x - 0.5, y - 0.5);
        let is_in =
            x >= 0.0 && y >= 0.0 && x + 1.0 < self.width as f64 && y + 1.0 < self.height as f64;
        if !is_in {
            return None;
        }
        let from = y as usize * self.width + x as usize;
        let (over, down) = (x.fract(), y.fract());
        let row = |from: usize| {
            f64::from(self.grey[from]) * (1.0 - over) + f64::from(self.grey[from + 1]) * over
        };
        Some(row(from) * (1.0 - down) + row(from + self.width) * down)
    }
}

fn eye(runs: [f64; 5]) -> Option<f64> {
    let size = runs.iter().sum::<f64>() / 7.0;
    let is_near =
        |(run, part): (&f64, &f64)| (run - part * size).abs() <= 0.5 * part.sqrt() * size + 0.35;
    (size >= SMALLEST && runs.iter().zip(&PARTS).all(is_near)).then_some(size)
}

impl Seen {
    pub fn of(picture: &Picture) -> Self {
        let calm = Calm::of(picture);
        let limits = calm.limits();
        Self { calm, limits }
    }

    fn is_dark(&self, x: usize, y: usize) -> bool {
        let limit = self.limits[y / CELL * self.calm.cells().0 + x / CELL];
        self.calm.grey[y * self.calm.width + x] < limit
    }

    fn arm(&self, from: (usize, usize), step: (isize, isize), most: isize) -> Option<[isize; 3]> {
        let is_dark = |far: isize| {
            let x = from.0.checked_add_signed(step.0 * far)?;
            let y = from.1.checked_add_signed(step.1 * far)?;
            (x < self.calm.width && y < self.calm.height).then(|| self.is_dark(x, y))
        };
        let mut far = 0;
        let mut ends = [0; 3];
        for (at, end) in ends.iter_mut().enumerate() {
            while far < most && is_dark(far) == Some(at % 2 == 0) {
                far += 1;
            }
            *end = far;
        }
        (ends[0] > 0 && far < most).then_some(ends)
    }

    fn through(&self, at: (usize, usize), step: (isize, isize), size: f64) -> Option<(f64, f64)> {
        let most = (size * LONGEST) as isize;
        let back = self.arm(at, (-step.0, -step.1), most)?;
        let on = self.arm(at, step, most)?;
        let runs = [
            back[2] - back[1],
            back[1] - back[0],
            back[0] + on[0] - 1,
            on[1] - on[0],
            on[2] - on[1],
        ];
        let size = eye(runs.map(|run| run as f64))?;
        Some(((on[0] - back[0]) as f64 / 2.0, size))
    }

    pub fn eyes(&self) -> Vec<Eye> {
        let mut eyes = Vec::new();
        for y in 0..self.calm.height {
            let mut runs = [0; 5];
            let mut was_dark = false;
            for x in 0..=self.calm.width {
                let is_dark = x < self.calm.width && self.is_dark(x, y);
                if is_dark != was_dark {
                    if was_dark && let Some(eye) = self.eye(runs, (x, y)) {
                        note(eye, &mut eyes);
                    }
                    runs.rotate_left(1);
                    runs[4] = 0;
                    was_dark = is_dark;
                }
                runs[4] += 1;
            }
        }
        eyes.sort_by_key(|eye| std::cmp::Reverse(eye.seen));
        eyes.truncate(MOST_EYES);
        eyes
    }

    fn eye(&self, runs: [usize; 5], (end, y): (usize, usize)) -> Option<Eye> {
        let size = eye(runs.map(|run| run as f64))?;
        let x = end - runs[4] - runs[3] - runs[2].div_ceil(2);
        let (down, high) = self.through((x, y), (0, 1), size)?;
        let middle = (y as f64 + down).round().max(0.0) as usize;
        let (over, wide) = self.through((x, middle.min(self.calm.height - 1)), (1, 0), size)?;
        (wide.max(high) <= wide.min(high) * UNEVEN).then_some(Eye {
            at: (x as f64 + over + 0.5, y as f64 + down + 0.5),
            size: (wide + high) / 2.0,
            seen: 1,
        })
    }
}

fn note(new: Eye, eyes: &mut Vec<Eye>) {
    let near = |one: f64, other: f64| (one - other).abs() < new.size * 2.0;
    let same = |eye: &&mut Eye| near(eye.at.0, new.at.0) && near(eye.at.1, new.at.1);
    let Some(eye) = eyes.iter_mut().find(same) else {
        if eyes.len() < MOST_SEEN {
            eyes.push(new);
        }
        return;
    };
    let seen = f64::from(eye.seen);
    let mean = |old: f64, new: f64| (old * seen + new) / (seen + 1.0);
    *eye = Eye {
        at: (mean(eye.at.0, new.at.0), mean(eye.at.1, new.at.1)),
        size: mean(eye.size, new.size),
        seen: eye.seen + 1,
    };
}
