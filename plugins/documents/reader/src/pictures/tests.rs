use super::turned::noted;
use crate::opened::Opened;
use crate::pdf::{Trouble, Unfolding};
use crate::reading::Picture;

fn unfolded(bytes: &[u8], page: usize) -> Option<Picture> {
    let (photo, place) = Opened::open(bytes.to_vec()).ok()?.photo(page)?;
    let mut unfolding = Unfolding::new(&photo.bytes, place)?;
    while unfolding.goes_on()? {}
    unfolding.finished()
}

fn drawn((name, bytes): (&str, &[u8])) -> Picture {
    let opened = Opened::open(bytes.to_vec()).unwrap();
    match opened.picture(0) {
        Ok(picture) => picture,
        Err(trouble) => {
            assert_eq!(trouble, Trouble::TooLarge, "{name}");
            unfolded(bytes, 0).unwrap()
        }
    }
}

fn shade(picture: &Picture, across: f64, down: f64) -> u8 {
    let x = (across * picture.width as f64) as usize;
    let y = (down * picture.height as f64) as usize;
    picture.grey[y * picture.width + x]
}

fn check(name: &str, picture: &Picture) {
    assert!(picture.width < picture.height, "{name}");
    assert!(shade(picture, 0.25, 0.12) < 20, "{name}: the black block");
    assert!(shade(picture, 0.75, 0.12) > 235, "{name}: the paper");
    let below = shade(picture, 0.75, 0.86);
    assert!(below < 130, "{name}: the coloured block is {below}");
}

macro_rules! file {
    ($name:literal) => {
        (
            $name,
            &include_bytes!(concat!("../../../tests/sheets/files/", $name))[..],
        )
    };
}

#[test]
fn every_usual_picture_is_seen_as_it_looks() {
    for (name, bytes) in [
        file!("plain.jpg"),
        file!("slow.jpg"),
        file!("turned.jpg"),
        file!("colour.png"),
        file!("grey.png"),
        file!("fax.png"),
        file!("table.png"),
        file!("deep.png"),
        file!("clear.png"),
        file!("clear.webp"),
        file!("plain.webp"),
        file!("fax.tif"),
        file!("packed.tif"),
        file!("flat.tif"),
    ] {
        check(name, &drawn((name, bytes)));
    }
}

#[test]
fn a_tiff_has_several_pages() {
    let (_, bytes) = file!("packed.tif");
    let opened = Opened::open(bytes.to_vec()).unwrap();
    assert_eq!(opened.pages(), Ok(2));
    assert!(opened.look(1).is_some() && opened.look(2).is_none());
    let second = unfolded(bytes, 1).unwrap();
    assert!(shade(&second, 0.75, 0.88) < 20);
    assert!(unfolded(bytes, 2).is_none());
}

#[test]
fn a_photo_read_in_strips_looks_the_same() {
    for (name, bytes) in [file!("plain.jpg"), file!("turned.jpg")] {
        check(name, &unfolded(bytes, 0).unwrap());
    }
}

#[test]
fn broken_pictures_are_refused() {
    for (_, bytes) in [
        file!("plain.jpg"),
        file!("colour.png"),
        file!("packed.tif"),
        file!("plain.webp"),
    ] {
        for size in [12, 40, bytes.len() / 2] {
            if let Ok(opened) = Opened::open(bytes[..size].to_vec()) {
                let _ = opened.pages().map(|_| opened.picture(0));
            }
            let _ = unfolded(&bytes[..size], 0);
        }
    }
    let mut huge = file!("grey.png").1.to_vec();
    huge[16..24].copy_from_slice(&[0x7F, 0xFF, 0xFF, 0xFF, 0x7F, 0xFF, 0xFF, 0xFF]);
    assert!(unfolded(&huge, 0).is_none());
    assert_eq!(noted(b"MM\0*\xFF\xFF\xFF\xFF"), None);
}
