use super::net::{Net, Run};
use super::picture::Picture;
use super::placing::{Placing, Point};

const SIDE: usize = 640;
const EDGE: usize = 32;
const STRIDES: [(usize, [&str; 4]); 3] = [
    (8, ["cls_8", "obj_8", "bbox_8", "kps_8"]),
    (16, ["cls_16", "obj_16", "bbox_16", "kps_16"]),
    (32, ["cls_32", "obj_32", "bbox_32", "kps_32"]),
];
const SURE: f32 = 0.7;
const SMALLEST: f32 = 20.0;
const OVERLAP: f32 = 0.3;
const MOST: usize = 24;
const CROP: usize = 112;
const PLACES: [Point; 5] = [
    (38.2946, 51.6963),
    (73.5318, 51.5014),
    (56.0252, 71.7366),
    (41.5493, 92.3655),
    (70.7299, 92.2041),
];
const FINDER_CUTS: &[&str] = &["189", "197", "201", "206", "214"];
const KNOWER_CUTS: &[&str] = &[
    "conv_3_dw_batchnormquant_scaled_output",
    "conv_4_relu",
    "conv_6_batchnorm",
    "conv_8_batchnormquant_scaled_output",
    "conv_10_dw_relu",
    "conv_12_dw_batchnorm",
    "conv_14_dw_batchnormquant_scaled_output",
];

#[derive(Clone, Debug)]
pub struct Face {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub sure: f32,
    marks: [Point; 5],
}

impl Face {
    fn overlap(&self, other: &Self) -> f32 {
        let wide =
            (self.left + self.width).min(other.left + other.width) - self.left.max(other.left);
        let high = (self.top + self.height).min(other.top + other.height) - self.top.max(other.top);
        let both = wide.max(0.0) * high.max(0.0);
        both / (self.width * self.height + other.width * other.height - both)
    }

    fn cut(&self, picture: &Picture) -> Option<Vec<f32>> {
        let back = Placing::between(&self.marks, &PLACES)?.back();
        let mut numbers = vec![0.0; CROP * CROP * 3];
        let (reds, rest) = numbers.split_at_mut(CROP * CROP);
        let (greens, blues) = rest.split_at_mut(CROP * CROP);
        for y in 0..CROP {
            for x in 0..CROP {
                let (left, top) = back.of((x as f32, y as f32));
                let [red, green, blue] = picture.between(left, top);
                let at = y * CROP + x;
                (reds[at], greens[at], blues[at]) = (red, green, blue);
            }
        }
        Some(numbers)
    }
}

pub struct Finder(Net);

pub struct Finding<'a> {
    run: Run<'a>,
    scale: f32,
    across: usize,
}

impl Finder {
    pub fn new(content: Vec<u8>) -> Option<Self> {
        Net::new(content, FINDER_CUTS).map(Self)
    }

    pub fn begin(&self, picture: &Picture) -> Option<Finding<'_>> {
        let scale = picture.width.max(picture.height) as f32 / SIDE as f32;
        let fit = |side: usize| ((side as f32 / scale).round() as usize).max(1);
        let (wide, high) = (fit(picture.width), fit(picture.height));
        let (width, height) = (wide.next_multiple_of(EDGE), high.next_multiple_of(EDGE));
        let mut numbers = vec![0.0; width * height * 3];
        let (blues, rest) = numbers.split_at_mut(width * height);
        let (greens, reds) = rest.split_at_mut(width * height);
        let at_middle = |place: usize| (place as f32 + 0.5) * scale - 0.5;
        for y in 0..high {
            for x in 0..wide {
                let [red, green, blue] = picture.between(at_middle(x), at_middle(y));
                let at = y * width + x;
                (reds[at], greens[at], blues[at]) = (red, green, blue);
            }
        }
        Some(Finding {
            run: self.0.begin([1, 3, height, width], numbers)?,
            scale,
            across: width,
        })
    }
}

impl Finding<'_> {
    pub fn goes_on(&mut self) -> Option<bool> {
        self.run.goes_on()
    }

    pub fn faces(&self) -> Option<Vec<Face>> {
        let mut found = Vec::new();
        for (stride, [is_face, is_thing, boxes, marks]) in STRIDES {
            let sure = self.run.answer(is_face)?;
            let thing = self.run.answer(is_thing)?;
            let boxes = self.run.answer(boxes)?;
            let marks = self.run.answer(marks)?;
            let each = sure.iter().zip(&thing);
            let each = each.zip(boxes.as_chunks::<4>().0);
            for (at, (((sure, thing), place), marks)) in
                each.zip(marks.as_chunks::<10>().0).enumerate()
            {
                let sure = (sure.clamp(0.0, 1.0) * thing.clamp(0.0, 1.0)).sqrt();
                if sure > SURE && place[2].exp() * stride as f32 >= SMALLEST {
                    found.push(self.face((at, stride), sure, place, marks));
                }
            }
        }
        found.sort_by(|one, other| other.sure.total_cmp(&one.sure));
        Some(apart(found))
    }

    fn face(
        &self,
        (at, stride): (usize, usize),
        sure: f32,
        place: &[f32; 4],
        marks: &[f32; 10],
    ) -> Face {
        let columns = self.across / stride;
        let (column, row) = ((at % columns) as f32, (at / columns) as f32);
        let real = stride as f32 * self.scale;
        let (width, height) = (place[2].exp() * real, place[3].exp() * real);
        let marks = marks.as_chunks::<2>().0;
        Face {
            left: (column + place[0]) * real - width / 2.0,
            top: (row + place[1]) * real - height / 2.0,
            width,
            height,
            sure,
            marks: std::array::from_fn(|mark| {
                let [x, y] = marks[mark];
                ((column + x) * real, (row + y) * real)
            }),
        }
    }
}

fn apart(found: Vec<Face>) -> Vec<Face> {
    let mut kept: Vec<Face> = Vec::new();
    for face in found {
        if kept.len() < MOST && kept.iter().all(|other| face.overlap(other) < OVERLAP) {
            kept.push(face);
        }
    }
    kept
}

pub struct Knower(Net);

pub struct Knowing<'a>(Run<'a>);

impl Knower {
    pub fn new(content: Vec<u8>) -> Option<Self> {
        Net::new(content, KNOWER_CUTS).map(Self)
    }

    pub fn begin(&self, picture: &Picture, face: &Face) -> Option<Knowing<'_>> {
        let run = self.0.begin([1, 3, CROP, CROP], face.cut(picture)?)?;
        Some(Knowing(run))
    }
}

impl Knowing<'_> {
    pub fn goes_on(&mut self) -> Option<bool> {
        self.0.goes_on()
    }

    pub fn traits(&self) -> Option<Vec<f32>> {
        let found = self.0.answer("fc1")?;
        let length = found.iter().map(|part| part * part).sum::<f32>().sqrt();
        (length > f32::EPSILON).then(|| found.iter().map(|part| part / length).collect())
    }
}
