use wildmatch::WildMatch;

const POINTER: &str = "version https://git-lfs.github.com/spec/v1";

pub struct Pointing {
    names: Vec<WildMatch>,
    paths: Vec<WildMatch>,
}

impl Pointing {
    pub fn of(attributes: &str) -> Self {
        let kept = attributes.lines().filter_map(|line| {
            let mut words = line.split_whitespace();
            let pattern = words.next().filter(|first| !first.starts_with('#'))?;
            words.any(|word| word == "filter=lfs").then_some(pattern)
        });
        let (mut names, mut paths) = (Vec::new(), Vec::new());
        for pattern in kept {
            let plain = pattern.trim_start_matches("**/");
            match plain.contains('/') {
                true => paths.push(WildMatch::new(plain.trim_start_matches('/'))),
                false => names.push(WildMatch::new(plain)),
            }
        }
        Self { names, paths }
    }

    pub fn has(&self, path: &str) -> bool {
        let name = crate::paths::name(path);
        self.names.iter().any(|one| one.matches(name))
            || self.paths.iter().any(|one| one.matches(path))
    }
}

pub fn is_pointer(text: &str) -> bool {
    text.starts_with(POINTER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_kept_elsewhere_are_known_by_the_list_of_git() {
        let held = Pointing::of(
            "# *.tex filter=lfs\n*.pdf filter=lfs diff=lfs merge=lfs -text\n*.bib text\n/raw/** filter=lfs\n**/film.mp4 filter=lfs\n",
        );
        for path in ["a.pdf", "b/c.pdf", "raw/a/b.dat", "x/film.mp4"] {
            assert!(held.has(path), "{path}");
        }
        for path in ["a.tex", "a.bib", "b/raw/a.dat", "a.pdf.tex"] {
            assert!(!held.has(path), "{path}");
        }
    }
}
