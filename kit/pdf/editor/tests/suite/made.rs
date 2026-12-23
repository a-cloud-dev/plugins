use pdf_editor::Desk;
use serde_json::{Value, json};

pub fn written(objects: &[String]) -> Vec<u8> {
    let mut out = String::from("%PDF-1.7\n");
    let mut places = Vec::new();
    for (at, object) in objects.iter().enumerate() {
        places.push(out.len());
        out.push_str(&format!("{} 0 obj\n{object}\nendobj\n", at + 1));
    }
    let table = out.len();
    out.push_str(&format!(
        "xref\n0 {}\n0000000000 65535 f \n",
        objects.len() + 1
    ));
    for place in places {
        out.push_str(&format!("{place:010} 00000 n \n"));
    }
    out.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R /Info 3 0 R >>\nstartxref\n{table}\n%%EOF\n",
        objects.len() + 1
    ));
    out.into_bytes()
}

pub fn stream(content: &str) -> String {
    format!(
        "<< /Length {} >>\nstream\n{content}\nendstream",
        content.len()
    )
}

pub fn pages(texts: &[&str]) -> Vec<u8> {
    let kids: Vec<String> = (0..texts.len())
        .map(|at| format!("{} 0 R", 5 + at * 2))
        .collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R /StrangeThing << /Keep (me) >> >>".to_string(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            texts.len()
        ),
        "<< /Title (Invented lease) /Author (Ada Example) >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_string(),
    ];
    for (at, text) in texts.iter().enumerate() {
        let lines: Vec<String> = text.lines().map(|line| format!("({line}) Tj T*")).collect();
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents {} 0 R /Resources << /Font << /F1 4 0 R >> >> >>",
            6 + at * 2
        ));
        objects.push(stream(&format!(
            "BT /F1 14 Tf 18 TL 72 760 Td {} ET",
            lines.join(" ")
        )));
    }
    written(&objects)
}

pub fn desk(bytes: Vec<u8>) -> Desk {
    Desk::open("lease.pdf", bytes, None, "Ada Example").unwrap()
}

pub fn act(desk: &mut Desk, order: Value) -> Value {
    desk.act(&order.to_string(), None)
        .unwrap_or_else(|error| panic!("{order}: {error}"))
}

pub fn ask(desk: &mut Desk, asked: Value) -> Value {
    serde_json::from_str(&desk.ask(&asked.to_string()).unwrap()).unwrap()
}

pub fn found(desk: &mut Desk, page: usize, words: &str) -> Vec<Value> {
    let hits = ask(desk, json!({ "ask": "find", "page": page, "words": words }));
    hits.as_array()
        .unwrap()
        .iter()
        .flat_map(|hit| hit["boxes"].as_array().unwrap().clone())
        .collect()
}

pub fn again(desk: &Desk) -> Desk {
    self::desk(desk.save().unwrap())
}

pub fn has(bytes: &[u8], words: &str) -> bool {
    bytes
        .windows(words.len())
        .any(|part| part == words.as_bytes())
}

pub fn unpacked(bytes: &[u8]) -> Vec<u8> {
    let mut out = bytes.to_vec();
    for at in 0..bytes.len().saturating_sub(8) {
        if !bytes[at..].starts_with(b"stream") || bytes[..at].ends_with(b"end") {
            continue;
        }
        let from = at
            + 6
            + bytes[at + 6..]
                .iter()
                .take_while(|byte| b"\r\n".contains(byte))
                .count();
        let plain = miniz_oxide::inflate::decompress_to_vec_zlib(&bytes[from..])
            .unwrap_or_else(|broken| broken.output);
        out.extend(plain);
    }
    out
}

pub fn one_page(content: String) -> Vec<u8> {
    written(&[
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [5 0 R] /Count 1 >>".to_string(),
        "<< /Title (One page) >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 6 0 R /Resources << /Font << /F1 4 0 R >> >> >>".to_string(),
        content,
    ])
}
