use super::{Picture, Unfolding};

fn unfolded(content: &[u8]) -> Option<Picture> {
    let mut unfolding = Unfolding::new(content.to_vec())?;
    while unfolding.goes_on()? {}
    unfolding.finished()
}

#[test]
fn a_photo_is_unfolded_small_and_upright() {
    let beach = unfolded(include_bytes!("../../tests/pictures/beach.jpg"));

    let beach = beach.map(|beach| (beach.width, beach.height, beach.colours.len()));
    assert_eq!(beach, Some((48, 64, 48 * 64 * 3)));
}

#[test]
fn a_broken_photo_is_left_out() {
    let beach = include_bytes!("../../tests/pictures/beach.jpg");

    assert_eq!(unfolded(b"no picture"), None);
    for end in (0..beach.len()).step_by(97) {
        let _ = unfolded(&beach[..end]);
    }
}
