use super::{PAPER, Picture};

const SMALLER: usize = 4;
const INK: u32 = 150;
const MOST: f64 = 5.0;
const COARSE: f64 = 0.5;
const FINE: f64 = 0.1;
const LEAST: f64 = 0.25;
const CLEARER: f64 = 1.03;
const PARTS: i64 = 1 << 16;

struct Dots {
    places: Vec<(f32, f32)>,
    reach: usize,
}

fn dots(picture: &Picture) -> Dots {
    let (width, height) = (picture.width, picture.height);
    let mut places = Vec::new();
    for y in (0..height - height % SMALLER).step_by(SMALLER) {
        for x in (0..width - width % SMALLER).step_by(SMALLER) {
            let sum: u32 = (0..SMALLER)
                .flat_map(|low| {
                    &picture.grey[(y + low) * width + x..(y + low) * width + x + SMALLER]
                })
                .map(|grey| u32::from(*grey))
                .sum();
            if sum <= INK * (SMALLER * SMALLER) as u32 {
                let across = (x as f32 - width as f32 / 2.0) / SMALLER as f32;
                let down = (y as f32 - height as f32 / 2.0) / SMALLER as f32;
                places.push((across, down));
            }
        }
    }
    let half = (width as f64).hypot(height as f64) / SMALLER as f64 / 2.0;
    Dots {
        places,
        reach: half.ceil() as usize + 1,
    }
}

fn evenness(dots: &Dots, degrees: f64) -> f64 {
    let mut rows = vec![0_u32; dots.reach * 2];
    let (sine, cosine) = degrees.to_radians().sin_cos();
    let (sine, cosine, reach) = (sine as f32, cosine as f32, dots.reach as f32);
    for (across, down) in &dots.places {
        let row = (down * cosine - across * sine + reach) as usize;
        if let Some(many) = rows.get_mut(row) {
            *many += 1;
        }
    }
    rows.iter().map(|many| f64::from(*many).powi(2)).sum()
}

fn best(dots: &Dots, from: f64, to: f64, step: f64) -> f64 {
    let many = ((to - from) / step).round() as u32;
    (0..=many)
        .map(|at| from + f64::from(at) * step)
        .map(|degrees| (degrees, evenness(dots, degrees)))
        .fold(
            (0.0, -1.0),
            |best, next| if next.1 > best.1 { next } else { best },
        )
        .0
}

fn lean(picture: &Picture) -> f64 {
    let dots = dots(picture);
    let rough = best(&dots, -MOST, MOST, COARSE);
    let lean = best(&dots, rough - COARSE, rough + COARSE, FINE);
    let is_clear = evenness(&dots, lean) > evenness(&dots, 0.0) * CLEARER;
    if is_clear && lean.abs() >= LEAST {
        lean
    } else {
        0.0
    }
}

pub fn straight(picture: Picture) -> Picture {
    let lean = lean(&picture);
    if lean == 0.0 {
        return picture;
    }
    let (width, height) = (picture.width, picture.height);
    let (sine, cosine) = lean.to_radians().sin_cos();
    let whole = |value: f64| (value * PARTS as f64) as i64;
    let (step_x, step_y) = (whole(cosine), whole(sine));
    let (middle_x, middle_y) = (width as f64 / 2.0, height as f64 / 2.0);
    let mut grey = vec![PAPER; picture.grey.len()];
    for (y, row) in grey.chunks_exact_mut(width).enumerate() {
        let low = y as f64 - middle_y;
        let mut from_x = whole(-middle_x * cosine - low * sine + middle_x);
        let mut from_y = whole(-middle_x * sine + low * cosine + middle_y);
        for out in row {
            if let Some(found) = between(&picture, from_x, from_y) {
                *out = found;
            }
            from_x += step_x;
            from_y += step_y;
        }
    }
    Picture { grey, ..picture }
}

fn between(picture: &Picture, x: i64, y: i64) -> Option<u8> {
    let left = usize::try_from(x / PARTS).ok()?;
    let top = usize::try_from(y / PARTS).ok()?;
    if x < 0 || y < 0 || left + 1 >= picture.width || top + 1 >= picture.height {
        return None;
    }
    let (over, under) = ((x % PARTS) >> 8, (y % PARTS) >> 8);
    let at = top * picture.width + left;
    let grey = |at: usize| i64::from(picture.grey[at]);
    let upper = grey(at) * (256 - over) + grey(at + 1) * over;
    let below = at + picture.width;
    let lower = grey(below) * (256 - over) + grey(below + 1) * over;
    u8::try_from((upper * (256 - under) + lower * under) >> 16).ok()
}
