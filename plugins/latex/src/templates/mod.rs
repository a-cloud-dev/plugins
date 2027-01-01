use acloud::prelude::*;

use crate::entries::Holds;
use crate::incoming::Brought;
use crate::language::is_german;

struct Part {
    path: &'static str,
    en: &'static str,
    de: &'static str,
}

macro_rules! part {
    ($folder:literal, $path:literal) => {
        Part {
            path: $path,
            en: include_str!(concat!($folder, "/en/", $path)),
            de: include_str!(concat!($folder, "/de/", $path)),
        }
    };
}

fn parts(name: &str) -> Option<Vec<Part>> {
    Some(match name {
        "blank" => vec![part!("blank", "main.tex")],
        "article" => vec![
            part!("article", "main.tex"),
            part!("article", "sources.bib"),
        ],
        "slides" => vec![part!("slides", "main.tex")],
        "thesis" => vec![
            part!("thesis", "main.tex"),
            part!("thesis", "chapters/introduction.tex"),
            part!("thesis", "chapters/method.tex"),
            part!("thesis", "sources.bib"),
        ],
        "letter" => vec![part!("letter", "main.tex")],
        "sheet" => vec![part!("sheet", "main.tex")],
        _ => return None,
    })
}

pub fn brought(name: &str) -> Result<Brought> {
    let parts = parts(name).ok_or_else(Error::not_found)?;
    let german = is_german();
    let text = |part: &Part| if german { part.de } else { part.en };
    let files = parts
        .iter()
        .map(|part| (part.path.to_owned(), Holds::Text(text(part).to_owned())));
    Ok(Brought {
        files: files.collect(),
        main: "main.tex".to_owned(),
        program: "pdftex".to_owned(),
        left_out: 0,
        waits: false,
    })
}
