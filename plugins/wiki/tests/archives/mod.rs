#![allow(dead_code)]

use std::io::{Cursor, Read, Write};

use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::kit::{Wiki, stored};

pub fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in files {
        writer
            .start_file(*name, SimpleFileOptions::default())
            .expect("a new file");
        writer.write_all(bytes).expect("written");
    }
    writer.finish().expect("finished").into_inner()
}

pub fn unzipped(bytes: Vec<u8>) -> Vec<(String, Vec<u8>)> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("a good archive");
    let mut all = Vec::new();
    for at in 0..archive.len() {
        let mut file = archive.by_index(at).expect("a file");
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).expect("its checksum is right");
        all.push((file.name().expect("a name").into_owned(), bytes));
    }
    all
}

pub fn moved_to(answer: &Answer) -> String {
    match answer {
        Answer::Redirect(to) => to.clone(),
        other => panic!("not started: {other:?}"),
    }
}

pub fn bring(wiki: &mut Wiki, key: &str, name: &str, bytes: &[u8]) -> (String, Value) {
    wiki.app.stand_ins().attach(name, "application/zip", bytes);
    let to = moved_to(&wiki.post(&format!("/spaces/{key}/import"), json!({})));
    wiki.app.run_jobs().expect("the jobs run");
    let shown = wiki.props(&to);
    (to, shown)
}

pub fn fetch(wiki: &mut Wiki, path: &str, form: &str) -> Vec<u8> {
    let to = moved_to(&wiki.post(path, json!({"form": form})));
    wiki.app.run_jobs().expect("the jobs run");
    let Answer::Page(page) = wiki.get(&to) else {
        panic!("the transfer is shown");
    };
    let blob = stored(
        page.files
            .first()
            .unwrap_or_else(|| panic!("no file: {}", page.props)),
    );
    wiki.app.stand_ins().blob(&blob).expect("kept").0.to_vec()
}

pub fn outline(wiki: &mut Wiki, key: &str) -> Vec<String> {
    let tree = wiki.props(&format!("/spaces/{key}/pages"))["frame"]["tree"].clone();
    let rows = tree.as_array().expect("a tree").clone();
    rows.iter()
        .map(|row| row["title"].as_str().unwrap_or_default().to_owned())
        .collect()
}

pub fn id_of(wiki: &mut Wiki, title: &str) -> i64 {
    let hits = wiki.props(&format!("/search?q={}", title.replace(' ', "%20")))["hits"].clone();
    let hits = hits.as_array().expect("hits").clone();
    let found = hits.iter().find(|hit| hit["title"] == title);
    found.unwrap_or_else(|| panic!("{title} is missing"))["id"]
        .as_i64()
        .expect("an id")
}
