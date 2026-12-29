use std::io::Cursor;

use super::facts;

const LATE_EVENING: i64 = 1_715_988_600;
const NOON: i64 = 1_688_472_000;

fn read(media_type: &str, bytes: &[u8]) -> super::Facts {
    facts(media_type, &mut Cursor::new(bytes)).unwrap_or_default()
}

#[test]
fn a_photo_says_when_where_and_with_what_it_was_taken() {
    let beach = read("image/jpeg", include_bytes!("../tests/pictures/beach.jpg"));

    assert_eq!(beach.taken, Some(LATE_EVENING));
    assert_eq!((beach.width, beach.height), (48, 64));
    assert_eq!(beach.camera, "Harbour H1");
    assert_eq!(beach.lens, "H 35mm");
    assert_eq!(beach.exposure, "1/250 s · f/1.8 · ISO 100 · 35 mm");
    let (latitude, longitude) = beach.place.unwrap_or_default();
    assert!((latitude - 48.2).abs() < 1e-6 && (longitude - 16.366_666).abs() < 1e-5);
}

#[test]
fn a_heic_photo_says_the_same() {
    let phone = read("image/heic", include_bytes!("../tests/pictures/phone.heic"));

    assert_eq!(phone.taken, Some(LATE_EVENING));
    assert_eq!((phone.width, phone.height), (128, 64));
}

#[test]
fn a_heic_photo_is_not_turned_twice() {
    let mut phone = include_bytes!("../tests/pictures/phone.heic").to_vec();
    assert_eq!(phone[550..554], [1, 0x12, 0, 3]);
    phone[559] = 6;

    let turned = read("image/heic", &phone);

    assert_eq!((turned.width, turned.height), (128, 64));
}

#[test]
fn a_heic_photo_may_describe_itself_at_its_end() {
    let phone = include_bytes!("../tests/pictures/phone.heic");
    let (start, rest) = phone.split_at(28);
    let (meta, pictures) = rest.split_at(407);
    let mut hidden = meta.to_vec();
    hidden[4..8].copy_from_slice(b"free");
    let long = 2 * 1024 * 1024_u32;
    let filling = [
        &long.to_be_bytes()[..],
        b"free",
        &vec![0; long as usize - 8],
    ]
    .concat();

    let late = [start, &hidden, pictures, &filling, meta].concat();

    assert_eq!(read("image/heic", &late), read("image/heic", phone));
}

#[test]
fn pictures_without_a_date_still_have_a_size() {
    let all: [(&str, &[u8]); 4] = [
        ("image/png", include_bytes!("../tests/pictures/plain.png")),
        ("image/webp", include_bytes!("../tests/pictures/plain.webp")),
        ("image/gif", include_bytes!("../tests/pictures/plain.gif")),
        ("image/avif", include_bytes!("../tests/pictures/plain.avif")),
    ];
    for (media_type, bytes) in all {
        let found = read(media_type, bytes);
        assert_eq!((found.width, found.height), (64, 48), "{media_type}");
        assert_eq!(found.taken, None);
    }
}

#[test]
fn a_video_says_when_and_how_long() {
    let both: [(&str, &[u8]); 2] = [
        ("video/mp4", include_bytes!("../tests/pictures/clip.mp4")),
        (
            "video/quicktime",
            include_bytes!("../tests/pictures/clip.mov"),
        ),
    ];
    for (media_type, bytes) in both {
        let clip = read(media_type, bytes);
        assert_eq!(clip.taken, Some(NOON), "{media_type}");
        assert_eq!((clip.width, clip.height, clip.seconds), (64, 48, 3));
    }
}

#[test]
fn broken_files_are_refused_and_never_stop_the_reader() {
    let whole: [(&str, &[u8]); 3] = [
        ("image/jpeg", include_bytes!("../tests/pictures/beach.jpg")),
        ("image/heic", include_bytes!("../tests/pictures/phone.heic")),
        ("video/mp4", include_bytes!("../tests/pictures/clip.mp4")),
    ];
    for (media_type, bytes) in whole {
        for end in 0..bytes.len() {
            let _ = facts(media_type, &mut Cursor::new(&bytes[..end]));
            let mut spoiled = bytes.to_vec();
            spoiled[end] ^= 0xff;
            let _ = facts(media_type, &mut Cursor::new(spoiled));
        }
    }
    assert!(facts("image/jpeg", &mut Cursor::new(b"no picture")).is_err());
    assert!(facts("video/mp4", &mut Cursor::new(b"no video")).is_err());
}
