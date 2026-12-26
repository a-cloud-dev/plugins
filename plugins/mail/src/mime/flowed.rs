struct Line<'a> {
    depth: usize,
    text: &'a str,
    goes_on: bool,
}

fn read(line: &str) -> Line<'_> {
    let bare = line.trim_start_matches('>');
    let text = bare.strip_prefix(' ').unwrap_or(bare);
    Line {
        depth: line.len() - bare.len(),
        text,
        goes_on: text.ends_with(' ') && text != "-- ",
    }
}

pub fn joined(text: &str, drops_space: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut open: Option<usize> = None;
    for line in text.split_inclusive('\n') {
        let has_end = line.ends_with('\n');
        let line = read(line.trim_end_matches('\n'));
        if open != Some(line.depth) || line.text == "-- " {
            if open.is_some() {
                out.push('\n');
            }
            out.extend(std::iter::repeat_n('>', line.depth));
            if line.depth > 0 {
                out.push(' ');
            }
        }
        let is_dropped = line.goes_on && drops_space;
        let kept = line.text.len() - usize::from(is_dropped);
        out.push_str(&line.text[..kept]);
        open = (line.goes_on && has_end).then_some(line.depth);
        if open.is_none() && has_end {
            out.push('\n');
        }
    }
    out
}
