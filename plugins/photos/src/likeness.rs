use crate::glance::{self, Small};

const HASH: usize = 16;
const TONES: usize = 48;
const FARTHEST: u32 = 7;
const LEAST_CONTRAST: f32 = 4.0;
const MOST_TONE_APART: u32 = 12;
const MOST_SHAPE_APART: f64 = 0.03;
const MOST_NEIGHBOURS: usize = 200;

pub fn of_whole(content: &[u8], shape: f64) -> Option<Vec<u8>> {
    let small = glance::small_of(content).or_else(|| glance::small_inside(content))?;
    print(&small, shape)
}

fn print(small: &Small, shape: f64) -> Option<Vec<u8>> {
    let inner = Inner::of(small, shape)?;
    let (wide, high) = (inner.greys(9, 8), inner.greys(8, 9));
    if contrast(&wide) < LEAST_CONTRAST {
        return None;
    }
    let across = (0..64).map(|at| wide[at / 8 * 9 + at % 8 + 1] > wide[at / 8 * 9 + at % 8]);
    let down = (0..64).map(|at| high[at + 8] > high[at]);
    let mut print = vec![0_u8; HASH];
    for (at, on) in across.chain(down).enumerate() {
        print[at / 8] |= u8::from(on) << (at % 8);
    }
    for at in 0..16 {
        print.extend(inner.tone(at % 4, at / 4, 4, 4).map(|part| part as u8));
    }
    Some(print)
}

struct Inner<'a> {
    from: &'a Small,
    left: usize,
    top: usize,
    width: usize,
    height: usize,
}

impl<'a> Inner<'a> {
    fn of(from: &'a Small, shape: f64) -> Option<Self> {
        let (width, height) = (from.width as f64, from.height as f64);
        let kept_width = width.min((height * shape).round()) as usize;
        let kept_height = height.min((width / shape).round()) as usize;
        (kept_width >= 9 && kept_height >= 9).then_some(Self {
            from,
            left: (from.width - kept_width) / 2,
            top: (from.height - kept_height) / 2,
            width: kept_width,
            height: kept_height,
        })
    }

    fn tone(&self, x: usize, y: usize, columns: usize, rows: usize) -> [f32; 3] {
        let mut sum = [0.0_f32; 3];
        let mut count = 0.0_f32;
        for line in y * self.height / rows..(y + 1) * self.height / rows {
            for column in x * self.width / columns..(x + 1) * self.width / columns {
                let at = ((self.top + line) * self.from.width + self.left + column) * 3;
                let colour = self.from.colours.get(at..at + 3).unwrap_or(&[0; 3]);
                for (sum, part) in sum.iter_mut().zip(colour) {
                    *sum += f32::from(*part);
                }
                count += 1.0;
            }
        }
        sum.map(|sum| sum / count.max(1.0))
    }

    fn greys(&self, columns: usize, rows: usize) -> Vec<f32> {
        let cells = (0..rows).flat_map(|y| (0..columns).map(move |x| (x, y)));
        cells
            .map(|(x, y)| {
                let [red, green, blue] = self.tone(x, y, columns, rows);
                red * 0.299 + green * 0.587 + blue * 0.114
            })
            .collect()
    }
}

fn contrast(greys: &[f32]) -> f32 {
    let count = greys.len() as f32;
    let middle = greys.iter().sum::<f32>() / count;
    let apart = greys.iter().map(|grey| (grey - middle).powi(2));
    (apart.sum::<f32>() / count).sqrt()
}

pub fn hash_of(print: &[u8]) -> Option<u128> {
    let hash = <[u8; HASH]>::try_from(print.get(..HASH)?).ok()?;
    Some(u128::from_le_bytes(hash))
}

pub fn is_near(one: u128, other: u128) -> bool {
    (one ^ other).count_ones() <= FARTHEST
}

pub fn is_alike(one: (&[u8], f64), other: (&[u8], f64)) -> bool {
    let (Some(left), Some(right)) = (hash_of(one.0), hash_of(other.0)) else {
        return false;
    };
    let tones = one.0[HASH..].iter().zip(&other.0[HASH..]);
    let apart: u32 = tones
        .map(|(left, right)| u32::from(left.abs_diff(*right)))
        .sum();
    is_near(left, right)
        && one.0.len() == other.0.len()
        && apart <= MOST_TONE_APART * TONES as u32
        && (one.1 / other.1 - 1.0).abs() <= MOST_SHAPE_APART
}

pub fn pairs(prints: &[u128]) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut order: Vec<usize> = (0..prints.len()).collect();
    for band in 0..HASH / 2 {
        let part = |at: &usize| (prints[*at] >> (band * 16)) as u16;
        order.sort_unstable_by_key(|at| (part(at), *at));
        for (start, one) in order.iter().enumerate() {
            let others = order[start + 1..].iter().take(MOST_NEIGHBOURS);
            for other in others.take_while(|other| part(other) == part(one)) {
                if is_near(prints[*one], prints[*other]) {
                    found.push((*one, *other));
                }
            }
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

#[cfg(test)]
mod tests {
    use super::{is_alike, of_whole, pairs, print};
    use crate::glance::Small;

    const BEACH: &[u8] = include_bytes!("../tests/pictures/beach.jpg");
    const HILLS_SMALL: &[u8] = include_bytes!("../tests/pictures/hills-small.jpg");
    const HILLS: &[u8] = include_bytes!("../tests/pictures/hills.jpg");

    fn seen(content: &[u8]) -> (Vec<u8>, f64) {
        let size = imagesize::blob_size(content).map(|size| size.width as f64 / size.height as f64);
        let shape = size.unwrap_or(1.0);
        (of_whole(content, shape).unwrap_or_default(), shape)
    }

    #[test]
    fn a_smaller_copy_is_known_and_another_picture_is_not() {
        let (beach, small, hills) = (seen(BEACH), seen(HILLS_SMALL), seen(HILLS));

        assert_eq!(beach.0.len(), 64);
        assert!(is_alike((&hills.0, hills.1), (&small.0, small.1)));
        assert!(!is_alike((&beach.0, beach.1), (&hills.0, hills.1)));
        assert!(!is_alike((&beach.0, beach.1), (&beach.0, beach.1 * 1.5)));
        assert!(!is_alike((&beach.0, beach.1), (&[], beach.1)));
    }

    #[test]
    fn an_empty_wall_is_like_nothing() {
        let wall = Small {
            width: 64,
            height: 48,
            colours: vec![200; 64 * 48 * 3],
        };
        assert_eq!(print(&wall, 4.0 / 3.0), None);
    }

    #[test]
    fn black_bars_around_a_small_picture_do_not_count() {
        let paint = |x: usize, y: usize| ((x * 3 + y * y) % 200) as u8;
        let picture = |bars: usize| Small {
            width: 60,
            height: 40 + 2 * bars,
            colours: (0..40 + 2 * bars)
                .flat_map(|y| (0..60).map(move |x| (x, y)))
                .flat_map(|(x, y)| match y.checked_sub(bars) {
                    Some(y) if y < 40 => [paint(x, y); 3],
                    _ => [0; 3],
                })
                .collect(),
        };
        assert_eq!(print(&picture(3), 1.5), print(&picture(0), 1.5));
        assert!(print(&picture(0), 1.5).is_some());
    }

    #[test]
    fn all_pairs_up_to_seven_signs_apart_are_found() {
        let start = 0x0123_4567_89ab_cdef_0f1e_2d3c_4b5a_6978_u128;
        let spread = (0..7).fold(start, |hash, at| hash ^ (1 << (at * 17)));
        let far = (0..8).fold(start, |hash, at| hash ^ (1 << (at * 16)));

        assert_eq!(pairs(&[start, !start, spread]), [(0, 2)]);
        assert!(pairs(&[start, far]).is_empty());
    }
}
