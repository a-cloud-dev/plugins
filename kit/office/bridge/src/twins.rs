const TWINS: &[(&str, &[&str])] = &[
    ("Carlito", &["calibri", "calibri light"]),
    ("Caladea", &["cambria"]),
    ("Liberation Sans", &["arial", "helvetica"]),
    ("Liberation Serif", &["times new roman", "times"]),
    ("Liberation Mono", &["courier new", "courier"]),
];

pub fn twin(family: &str) -> Option<&'static str> {
    let wanted = |name: &str| {
        TWINS
            .iter()
            .find(|(own, names)| {
                own.eq_ignore_ascii_case(name)
                    || names.iter().any(|known| known.eq_ignore_ascii_case(name))
            })
            .map(|(own, _)| *own)
    };
    family.split(';').find_map(|name| wanted(name.trim()))
}

#[cfg(test)]
mod tests {
    use super::twin;

    #[test]
    fn a_font_of_the_original_is_drawn_by_the_one_with_the_same_widths() {
        assert_eq!(twin("Calibri"), Some("Carlito"));
        assert_eq!(twin("Aptos; Times New Roman"), Some("Liberation Serif"));
        assert_eq!(twin("caladea"), Some("Caladea"));
        assert_eq!(twin("Verdana"), None);
    }
}
