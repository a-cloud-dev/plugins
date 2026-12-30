use acloud::blobs;
use acloud::prelude::*;

use crate::editing::Added;
use crate::{pictures, rights};

struct Design {
    name: &'static str,
    bytes: &'static [u8],
}

macro_rules! design {
    ($name:literal) => {
        Design {
            name: $name,
            bytes: include_bytes!(concat!("designs/", $name, ".webp")),
        }
    };
}

const DESIGNS: [Design; 8] = [
    design!("sea"),
    design!("hills"),
    design!("dunes"),
    design!("dusk"),
    design!("tiles"),
    design!("confetti"),
    design!("sun"),
    design!("lines"),
];

pub fn of_starter(starter: &str) -> Option<&'static str> {
    match starter {
        "feedback" => Some("sea"),
        "registration" => Some("hills"),
        "order" => Some("dunes"),
        "request" => Some("lines"),
        "quiz" => Some("confetti"),
        _ => None,
    }
}

pub fn draw(form: Id, name: &str) -> Result<Id> {
    let mut known = DESIGNS.iter();
    let design = known.find(|one| one.name == name);
    let design = design.ok_or_else(Error::not_found)?;
    let mut file = blobs::create(&format!("{name}.webp"), "image/webp")?;
    file.write(design.bytes)?;
    pictures::take(form, &[file.finish()?])
}

pub fn choose(form: Id, name: &str) -> Result<Added> {
    rights::to_edit(form)?;
    Ok(Added {
        picture: draw(form, name)?,
    })
}
