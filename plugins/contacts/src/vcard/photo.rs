use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::read::props;
use super::{Node, Prop};

const TYPES: [(&str, &str, &[u8]); 4] = [
    ("image/jpeg", "JPEG", &[0xff, 0xd8, 0xff]),
    ("image/png", "PNG", &[0x89, b'P', b'N', b'G']),
    ("image/gif", "GIF", b"GIF8"),
    ("image/webp", "WEBP", b"RIFF"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
}

impl Picture {
    pub fn new(bytes: Vec<u8>) -> Option<Self> {
        let (media_type, ..) = TYPES.iter().find(|(.., head)| bytes.starts_with(head))?;
        Some(Self { media_type, bytes })
    }

    pub fn from_address(address: &str) -> Option<Self> {
        let (head, data) = address.strip_prefix("data:")?.split_once(',')?;
        head.ends_with(";base64").then_some(())?;
        Self::new(STANDARD.decode(data.trim()).ok()?)
    }
}

fn encoded(prop: &Prop) -> Option<&str> {
    let is_encoded = prop
        .param("ENCODING")
        .is_some_and(|how| how.eq_ignore_ascii_case("b") || how.eq_ignore_ascii_case("base64"));
    if is_encoded {
        return Some(&prop.value);
    }
    let (_, data) = prop.value.strip_prefix("data:")?.split_once(',')?;
    Some(data)
}

fn holds_picture(prop: &Prop) -> bool {
    super::read::base_name(prop) == "PHOTO" && encoded(prop).is_some()
}

pub fn picture(node: &Node) -> Option<Picture> {
    let data: String = props(node, "PHOTO")
        .find_map(encoded)?
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    Picture::new(STANDARD.decode(data).ok()?)
}

pub fn take_picture(node: &mut Node) -> Option<Picture> {
    let found = picture(node)?;
    node.retain_props(|prop| !holds_picture(prop));
    Some(found)
}

fn is_photo(line: &str) -> bool {
    let name = line.split([':', ';']).next().unwrap_or_default();
    let name = name.rsplit('.').next().unwrap_or_default();
    name.eq_ignore_ascii_case("PHOTO")
}

pub fn picture_place(data: &str, bare: &Node) -> Option<(usize, usize)> {
    let (mut at, mut found, mut is_inside) = (0, None, false);
    let mut rest = String::new();
    for line in data.split_inclusive('\n') {
        let size = line.chars().count();
        if !line.starts_with([' ', '\t']) {
            is_inside = is_photo(line);
            if is_inside && found.replace((at, 0)).is_some() {
                return None;
            }
        }
        match found.as_mut().filter(|_| is_inside) {
            Some((_, whole)) => *whole += size,
            None => rest.push_str(line),
        }
        at += size;
    }
    let is_exact = super::parse(&rest).is_ok_and(|node| node.render() == bare.render());
    found.filter(|_| is_exact)
}

pub fn set_picture(node: &mut Node, wanted: Option<&Picture>) {
    node.retain_props(|prop| super::read::base_name(prop) != "PHOTO");
    let Some(wanted) = wanted else {
        return;
    };
    let data = STANDARD.encode(&wanted.bytes);
    let is_newer = node
        .get("VERSION")
        .is_some_and(|prop| prop.value.starts_with('4'));
    let kind = TYPES
        .iter()
        .find(|(known, ..)| *known == wanted.media_type)
        .map_or("JPEG", |(_, kind, _)| kind);
    node.push(if is_newer {
        let address = format!("data:{};base64,{data}", wanted.media_type);
        Prop::new("PHOTO", &[], &address)
    } else {
        Prop::new("PHOTO", &[("ENCODING", "b"), ("TYPE", kind)], &data)
    });
}
