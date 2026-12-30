use acloud::prelude::*;

use crate::language::refuse;

const MOST_BYTES: usize = 240;
const MOST_DEEP: usize = 12;
const TEXTS: [&str; 34] = [
    "tex",
    "ltx",
    "bib",
    "cls",
    "sty",
    "bst",
    "bbx",
    "cbx",
    "lbx",
    "dbx",
    "def",
    "cfg",
    "clo",
    "fd",
    "ldf",
    "tikz",
    "pgf",
    "asy",
    "txt",
    "md",
    "csv",
    "tsv",
    "dat",
    "json",
    "yaml",
    "yml",
    "ist",
    "gst",
    "bbl",
    "gls",
    "latexmkrc",
    "lua",
    "py",
    "dtx",
];
const LEAVINGS: [&str; 24] = [
    "aux",
    "log",
    "out",
    "toc",
    "lof",
    "lot",
    "blg",
    "bcf",
    "fls",
    "fdb_latexmk",
    "nav",
    "snm",
    "vrb",
    "ilg",
    "ind",
    "idx",
    "glo",
    "acn",
    "acr",
    "alg",
    "glg",
    "xdv",
    "dvi",
    "synctex",
];

pub fn inside(folder: &str, name: &str) -> String {
    match folder {
        "" => name.to_owned(),
        folder => format!("{folder}/{name}"),
    }
}

pub fn free(path: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let name = path.len() - name(path).len();
    let dot = path[name..].rfind('.').map_or(path.len(), |at| name + at);
    let (start, ending) = path.split_at(dot);
    (2..)
        .map(|number| format!("{start}-{number}{ending}"))
        .find(|path| !is_taken(path))
        .filter(|_| is_taken(path))
        .unwrap_or_else(|| path.to_owned())
}

pub fn ending(path: &str) -> String {
    let name = name(path);
    let after = name.rsplit_once('.').map_or(name, |(_, ending)| ending);
    after.to_lowercase()
}

pub fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn folders(path: &str) -> Vec<String> {
    let cuts = path.match_indices('/').map(|(at, _)| at);
    cuts.map(|at| path[..at].to_owned()).collect()
}

pub fn may_be_text(path: &str) -> bool {
    let ending = ending(path);
    TEXTS.contains(&ending.as_str()) || !name(path).contains('.')
}

fn is_dotted(part: &str) -> bool {
    part.starts_with('.') && ![".", ".."].contains(&part)
}

pub fn is_leaving(path: &str) -> bool {
    let name = name(path);
    let is_hidden = path.split('/').any(is_dotted) || path.starts_with("__MACOSX/");
    let is_made = LEAVINGS.contains(&ending(path).as_str()) || name.ends_with(".synctex.gz");
    is_hidden || is_made || name == "Thumbs.db"
}

fn is_plain(part: &str) -> bool {
    let is_odd = |c: char| c.is_control() || "\\\"<>:|?*".contains(c);
    !part.is_empty() && part.trim() == part && part != "." && part != ".." && !part.contains(is_odd)
}

pub fn clean(path: &str) -> Result<String> {
    let path = path.trim().trim_matches('/');
    let is_good = path.len() <= MOST_BYTES
        && path.split('/').count() <= MOST_DEEP
        && path.split('/').all(is_plain);
    if is_good {
        return Ok(path.to_owned());
    }
    Err(refuse(
        "This name does not work. Leave out signs such as : ? * and quotes",
        "Dieser Name geht nicht. Lass Zeichen wie : ? * und Anführungszeichen weg",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_name_gets_the_next_number() {
        let taken = ["a.b/quay.png", "a.b/quay-2.png", "a.b/quay"];
        let free = |path| super::free(path, |path| taken.contains(&path));
        assert_eq!(free("a.b/quay.png"), "a.b/quay-3.png");
        assert_eq!(free("a.b/quay"), "a.b/quay-2");
        assert_eq!(free("quay.png"), "quay.png");
    }

    #[test]
    fn a_path_names_all_folders_above_it() {
        assert_eq!(folders("a/b/c.tex"), ["a", "a/b"]);
        assert!(folders("main.tex").is_empty());
    }

    #[test]
    fn what_a_run_leaves_behind_is_no_source() {
        assert!(is_leaving("main.aux"));
        assert!(is_leaving("out/main.synctex.gz"));
        assert!(is_leaving("__MACOSX/main.tex"));
        assert!(is_leaving(".github/workflows/build.yml"));
        assert!(is_leaving("a/.b/main.tex"));
        assert!(!is_leaving("../main.tex"));
        assert!(!is_leaving("main.bbl"));
        assert!(!is_leaving("figures/log.png"));
    }

    #[test]
    fn a_path_cannot_leave_its_project() {
        for path in ["../main.tex", "a/../b", "a//b", "a\\b", "", " ", "a/ b"] {
            assert!(!path.split('/').all(is_plain), "{path}");
        }
    }
}
