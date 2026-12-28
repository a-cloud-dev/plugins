use std::collections::BTreeMap;
use std::io::Cursor;

use image::{DynamicImage, ImageFormat, ImageReader};
use office_bridge::Package;

const DRAWINGS: &str = "xl/drawings/drawing";
const MEDIA: &str = "xl/media/";
const PICTURE: &str = "<xdr:blipFill";
const CROP: &str = "<a:srcRect";
const CROP_END: &str = "</a:srcRect";
const EMBED: &str = "r:embed";
const SIDES: [&str; 4] = ["l", "t", "r", "b"];
const WHOLE: f64 = 100_000.0;
const MARK: &str = "a-cloud:cropped:";
const MARK_LENGTH: usize = MARK.len() + 16;
const KIND: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const LARGEST: u64 = 512 * 1024 * 1024;

type Parts = BTreeMap<String, Vec<u8>>;

struct Whole {
    bytes: Vec<u8>,
    crop: String,
}

#[derive(Default)]
pub(crate) struct Cropped {
    wholes: BTreeMap<Vec<u8>, Whole>,
}

pub(crate) fn attribute<'a>(text: &'a str, name: &str) -> Option<(usize, &'a str)> {
    text.match_indices(name).find_map(|(at, _)| {
        if !text[..at].ends_with(char::is_whitespace) {
            return None;
        }
        let rest = text[at + name.len()..].trim_start().strip_prefix('=')?;
        let rest = rest.trim_start();
        let quote = rest.chars().next().filter(|sign| "\"'".contains(*sign))?;
        let (value, _) = rest[1..].split_once(quote)?;
        Some((text.len() - rest.len() + 1, value))
    })
}

fn cut(fill: &str) -> Option<(usize, usize, String)> {
    let start = fill.find(CROP)?;
    let mut end = start + fill[start..].find('>')? + 1;
    let tag = &fill[start..end];
    if !tag.ends_with("/>") {
        let close = end + fill[end..].find(CROP_END)?;
        end = close + fill[close..].find('>')? + 1;
    }
    let crop = tag.trim_end_matches(['/', '>']).to_owned() + "/>";
    Some((start, end, crop))
}

fn mark(bytes: &[u8], crop: &str) -> Vec<u8> {
    let all = bytes.iter().chain(crop.as_bytes());
    let mixed = all.fold(0xcbf2_9ce4_8422_2325_u64, |mixed, byte| {
        (mixed ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{MARK}{mixed:016x}").into_bytes()
}

pub(crate) fn is_cut(bytes: &[u8]) -> bool {
    tail(bytes).is_some_and(|tail| tail.starts_with(MARK.as_bytes()))
}

fn tail(bytes: &[u8]) -> Option<&[u8]> {
    bytes.get(bytes.len().checked_sub(MARK_LENGTH)?..)
}

pub(crate) fn decoded(bytes: &[u8]) -> Option<(DynamicImage, ImageFormat)> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let format = reader.format()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(LARGEST);
    reader.limits(limits);
    Some((reader.decode().ok()?, format))
}

pub(crate) fn encoded(picture: &DynamicImage, format: ImageFormat) -> Option<Vec<u8>> {
    let mut out = Cursor::new(Vec::new());
    if format == ImageFormat::Jpeg {
        let plain = DynamicImage::ImageRgb8(picture.to_rgb8());
        plain.write_to(&mut out, format).ok()?;
    } else {
        picture.write_to(&mut out, ImageFormat::Png).ok()?;
    }
    Some(out.into_inner())
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn pixels(length: f64) -> u32 {
    length.round().max(0.0) as u32
}

fn shown(bytes: &[u8], sides: [f64; 4]) -> Option<Vec<u8>> {
    if sides.iter().any(|side| *side < 0.0) {
        return None;
    }
    let (picture, format) = decoded(bytes)?;
    let [left, top, right, bottom] = sides;
    let [wide, high] = [picture.width(), picture.height()].map(f64::from);
    let [x, y] = [pixels(left * wide), pixels(top * high)];
    let [x, y] = [x.min(picture.width() - 1), y.min(picture.height() - 1)];
    let w = pixels((1.0 - left - right) * wide).max(1);
    let h = pixels((1.0 - top - bottom) * high).max(1);
    encoded(&picture.crop_imm(x, y, w, h), format)
}

fn sides(crop: &str) -> [f64; 4] {
    SIDES.map(|side| {
        let value = attribute(crop, side).and_then(|(_, value)| value.parse::<f64>().ok());
        value.unwrap_or_default() / WHOLE
    })
}

fn relations(drawing: &str) -> String {
    drawing.replacen("xl/drawings/", "xl/drawings/_rels/", 1) + ".rels"
}

pub(crate) fn target(relations: &str, id: &str) -> Option<String> {
    let mut all = relations.split("<Relationship").skip(1);
    let own = all.find(|one| attribute(one, "Id").is_some_and(|(_, own)| own == id))?;
    let (_, target) = attribute(own, "Target")?;
    let target = target.trim_start_matches('/');
    Some(target.replacen("../", "xl/", 1))
}

fn drawings(package: &mut Package) -> Vec<(String, String, String)> {
    let names = package.names().into_iter();
    let names = names.filter(|name| name.starts_with(DRAWINGS));
    let mut read = |name: &str| String::from_utf8(package.read(name)?).ok();
    names
        .filter_map(|name| Some((read(&name)?, read(&relations(&name))?, name)))
        .collect()
}

impl Cropped {
    pub(crate) fn of(bytes: &[u8]) -> Option<(Self, Vec<u8>)> {
        let mut package = Package::open(bytes)?;
        let mut cropped = Self::default();
        let mut changed = Parts::new();
        for (text, mut links, name) in drawings(&mut package) {
            if !text.contains(CROP) {
                continue;
            }
            let mut parts = text.split(PICTURE);
            let mut out = parts.next().unwrap_or_default().to_owned();
            for part in parts {
                out.push_str(PICTURE);
                let cut = cropped.take(&mut package, &mut links, &mut changed, part);
                out.push_str(cut.as_deref().unwrap_or(part));
            }
            changed.insert(relations(&name), links.into_bytes());
            changed.insert(name, out.into_bytes());
        }
        if cropped.wholes.is_empty() {
            return None;
        }
        Some((cropped, package.with(&changed)?))
    }

    fn take(
        &mut self,
        package: &mut Package,
        links: &mut String,
        changed: &mut Parts,
        part: &str,
    ) -> Option<String> {
        let (fill, _) = part.split_once("</xdr:blipFill>")?;
        let (start, end, crop) = cut(fill)?;
        let sides = sides(&crop);
        if sides.iter().all(|side| *side == 0.0) {
            return None;
        }
        let (at, old) = attribute(&fill[..start], EMBED)?;
        let place = target(links, old)?;
        let bytes = package.read(&place)?;
        let mark = mark(&bytes, &crop);
        let mut seen = shown(&bytes, sides).unwrap_or_else(|| bytes.clone());
        seen.extend(&mark);
        self.wholes.insert(mark, Whole { bytes, crop });

        let number = changed.len();
        let ending = place.rsplit('.').next()?;
        let (id, file) = (
            format!("cropped{number}"),
            format!("cropped{number}.{ending}"),
        );
        let link = format!(
            "<Relationship Id=\"{id}\" Type=\"{KIND}\" Target=\"../media/{file}\"/></Relationships>"
        );
        *links = links.replacen("</Relationships>", &link, 1);
        changed.insert(format!("{MEDIA}{file}"), seen);
        let (before, after) = (&part[..at], &part[at + old.len()..start]);
        Some(format!("{before}{id}{after}{}", &part[end..]))
    }

    pub(crate) fn join(&mut self, other: Self) {
        self.wholes.extend(other.wholes);
    }

    pub(crate) fn back_in(&self, saved: Vec<u8>) -> Vec<u8> {
        if self.wholes.is_empty() {
            return saved;
        }
        self.put(&saved).unwrap_or(saved)
    }

    fn put(&self, saved: &[u8]) -> Option<Vec<u8>> {
        let mut package = Package::open(saved)?;
        let (mut changed, mut crops) = (Parts::new(), BTreeMap::new());
        let mut names = package.names();
        names.retain(|name| name.starts_with(MEDIA));
        for name in names {
            let bytes = package.read(&name)?;
            if let Some(whole) = tail(&bytes).and_then(|tail| self.wholes.get(tail)) {
                changed.insert(name.clone(), whole.bytes.clone());
                crops.insert(name, &whole.crop);
            }
        }
        if crops.is_empty() {
            return None;
        }
        for (text, links, name) in drawings(&mut package) {
            let mut parts = text.split(PICTURE);
            let mut out = parts.next().unwrap_or_default().to_owned();
            for part in parts {
                out.push_str(PICTURE);
                let cut = || {
                    let place = target(&links, attribute(part, EMBED)?.1)?;
                    let at = part.find("<a:stretch")?;
                    let crop = crops.get(&place)?;
                    Some(format!("{}{crop}{}", &part[..at], &part[at..]))
                };
                out.push_str(&cut().unwrap_or_else(|| part.to_owned()));
            }
            changed.insert(name, out.into_bytes());
        }
        package.with(&changed)
    }
}
