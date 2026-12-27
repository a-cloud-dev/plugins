use pdfcraft_engine::Rgb;
use pdfcraft_render::PageInfo;

pub type Area = [f64; 4];
pub type Point = [f64; 2];

pub fn color(text: &str) -> Option<Rgb> {
    let digits = text
        .strip_prefix('#')
        .filter(|digits| digits.len() == 6 && digits.is_ascii())?;
    let part = |at: usize| {
        u8::from_str_radix(digits.get(at..at + 2)?, 16)
            .ok()
            .map(|part| f64::from(part) / 255.0)
    };
    Some([part(0)?, part(2)?, part(4)?])
}

pub fn point(page: &PageInfo, at: Point) -> Point {
    page.view_to_user_f64(at[0], at[1])
}

pub fn area(page: &PageInfo, area: Area) -> [f64; 4] {
    let a = point(page, [area[0], area[1]]);
    let b = point(page, [area[0] + area[2], area[1] + area[3]]);
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[0].max(b[0]),
        a[1].max(b[1]),
    ]
}

pub fn quad(page: &PageInfo, area: Area) -> [f64; 8] {
    let [x, y, width, height] = area;
    let corners = [
        [x, y],
        [x + width, y],
        [x, y + height],
        [x + width, y + height],
    ]
    .map(|at| point(page, at));
    let [a, b, c, d] = corners;
    [a[0], a[1], b[0], b[1], c[0], c[1], d[0], d[1]]
}

pub fn shown(page: &PageInfo, rect: [f64; 4]) -> Area {
    let a = page.user_to_view_f64(rect[0], rect[1]);
    let b = page.user_to_view_f64(rect[2], rect[3]);
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        (a[0] - b[0]).abs(),
        (a[1] - b[1]).abs(),
    ]
}
