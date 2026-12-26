use acloud::serde_json::json;

use crate::archives::{bring, fetch, id_of, unzipped, zipped};
use crate::kit::Wiki;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n1234567890";

#[test]
fn files_too_large_for_one_step_are_unpacked_in_parts() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let mut film = Vec::new();
    while film.len() < 40 * 1024 * 1024 {
        film.extend_from_slice(format!("{} knots, ", film.len() * 7919 % 100_003).as_bytes());
    }
    let map: Vec<u8> = [PNG, &film[..12 * 1024 * 1024]].concat();
    let text = b"# Pier\n\n[Film](film.bin) [Log](log.bin) ![Map](map.png)\n\nWords stay.";
    let bytes = zipped(&[
        ("Pier.md", text),
        ("film.bin", &film),
        ("log.bin", &film[..12 * 1024 * 1024]),
        ("map.png", &map),
    ]);
    let (_, shown) = bring(&mut wiki, "TEAM", "export.zip", &bytes);
    assert_eq!(shown["state"], "done", "{shown}");
    assert_eq!(shown["problems"], json!([]));
    let page = id_of(&mut wiki, "Pier");
    let held = wiki.props(&format!("/pages/{page}"))["attachments"].clone();
    let rows = held.as_array().expect("attachments");
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for row in rows {
        let blob = row["blob"].as_str().expect("a blob");
        let held = wiki.app.stand_ins();
        let (bytes, is_kept) = held.blob(blob).expect("stored");
        assert!(is_kept);
        let name = row["name"].as_str().unwrap_or_default().to_owned();
        files.push((name, bytes.to_vec()));
    }
    files.sort();
    let names: Vec<&str> = files.iter().map(|one| one.0.as_str()).collect();
    assert_eq!(names, ["film.bin", "log.bin", "map.png"]);
    assert!(files[0].1 == film, "the film is whole");
    assert!(files[2].1 == map, "the picture is whole");
}

#[test]
fn large_files_leave_with_the_export_whole() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Pier", "Words");
    let film: Vec<u8> = (0..75 * 1024 * 1024u32)
        .map(|at| (at.wrapping_mul(2_654_435_761) >> 13) as u8)
        .collect();
    for (name, bytes) in [("a.png", PNG), ("film.bin", &film), ("z.png", PNG)] {
        wiki.app
            .stand_ins()
            .attach(name, "application/octet-stream", bytes);
        wiki.post(&format!("/pages/{page}/attachments"), json!({}));
    }
    let files = unzipped(fetch(&mut wiki, "/spaces/TEAM/export", "markdown"));
    let names: Vec<&str> = files.iter().map(|one| one.0.as_str()).collect();
    let place = format!("files/{page}");
    let wanted = [
        "Home.md".to_owned(),
        format!("{place}/a.png"),
        format!("{place}/film.bin"),
        format!("{place}/z.png"),
        "Pier.md".to_owned(),
    ];
    assert_eq!(names, wanted);
    assert!(files[2].1 == film, "the film is whole");
}
