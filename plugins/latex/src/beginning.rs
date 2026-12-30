use crate::entries::Holds;
use crate::paths;

fn says(text: &str, wanted: &str) -> bool {
    text.match_indices(wanted).any(|(at, _)| {
        let start = text[..at].rfind('\n').map_or(0, |end| end + 1);
        !text[start..at].contains('%')
    })
}

pub fn started(files: &[(String, Holds)]) -> (String, String) {
    let texts = files.iter().filter_map(|(path, holds)| match holds {
        Holds::Text(text) if paths::ending(path) == "tex" => Some((path, text)),
        _ => None,
    });
    let mut mains: Vec<(&String, &String)> = texts
        .filter(|(_, text)| says(text, "\\documentclass"))
        .collect();
    mains.sort_by_key(|(path, text)| {
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        let is_pattern = folder.to_lowercase().contains("template");
        let is_whole = says(text, "\\begin{document}") || says(text, "\\input{");
        let depth = path.matches('/').count();
        (
            is_pattern,
            !is_whole,
            depth,
            *path != "main.tex",
            path.len(),
        )
    });
    let Some((path, text)) = mains.first() else {
        return (String::new(), "pdftex".to_owned());
    };
    ((*path).clone(), program_of(text, files).to_owned())
}

pub fn program_of(main: &str, files: &[(String, Holds)]) -> &'static str {
    let asked = main.lines().take(20).find_map(|line| {
        let line = line.trim_start_matches(['%', ' ']).to_lowercase();
        line.strip_prefix("!tex")
            .map(|rest| rest.contains("xelatex") || rest.contains("lualatex"))
    });
    let is_set = files.iter().any(|(path, holds)| match holds {
        Holds::Text(text) => {
            paths::name(path).ends_with("latexmkrc") && says(text, "$pdf_mode = 5")
        }
        _ => false,
    });
    let needs = [
        "{fontspec}",
        "{unicode-math}",
        "{polyglossia}",
        "{xeCJK}",
        "{mathspec}",
    ];
    let is_needed = needs.iter().any(|name| says(main, name));
    if asked.unwrap_or(is_set || is_needed) {
        "xetex"
    } else {
        "pdftex"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(path: &str, text: &str) -> (String, Holds) {
        (path.to_owned(), Holds::Text(text.to_owned()))
    }

    #[test]
    fn a_folder_of_templates_comes_last() {
        let whole = "\\documentclass{article}\n\\begin{document}";
        let files = [
            text("templates/a.tex", whole),
            text("reply/letter.tex", whole),
        ];
        assert_eq!(started(&files).0, "reply/letter.tex");
    }

    #[test]
    fn the_main_file_is_the_one_that_begins_a_document() {
        let files = [
            text("a.tex", "%\\documentclass{x}"),
            text("preamble.tex", "\\documentclass{book}"),
            text(
                "parts/thesis.tex",
                "\\documentclass{book}\n\\begin{document}",
            ),
        ];
        assert_eq!(
            started(&files),
            ("parts/thesis.tex".to_owned(), "pdftex".to_owned())
        );
    }

    #[test]
    fn fonts_of_the_system_ask_for_the_other_program() {
        let files = [text(
            "main.tex",
            "\\documentclass{article}\n\\usepackage{fontspec}\n\\begin{document}",
        )];
        assert_eq!(started(&files).1, "xetex");
        let files = [text(
            "main.tex",
            "% !TeX program = xelatex\n\\documentclass{article}\n\\begin{document}",
        )];
        assert_eq!(started(&files).1, "xetex");
    }
}
