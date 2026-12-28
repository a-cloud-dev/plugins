use serde_json::{Value, json};

const SHADES: f64 = 5.0;
const TILE: usize = 8;

pub fn tiles(picture: &[u8], width: usize) -> Value {
    let rows = picture.chunks(width * 4 * TILE);
    let sums = rows.map(|rows| {
        let mut sums = vec![0_u32; width.div_ceil(TILE) * 4];
        for (at, byte) in rows.iter().enumerate() {
            let column = (at / 4) % width;
            sums[column / TILE * 4 + at % 4] += u32::from(*byte);
        }
        let area = f64::from(u32::try_from(TILE * TILE).unwrap_or(1)) * SHADES;
        let shades = sums.into_iter().map(|sum| f64::from(sum) / area);
        shades.collect::<Vec<_>>()
    });
    json!(sums.collect::<Vec<_>>())
}
