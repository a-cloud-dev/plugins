use std::collections::HashSet;

pub fn free(taken: &HashSet<String>, wanted: &str, extension: &str) -> String {
    let first = format!("{wanted}.{extension}");
    std::iter::once(first)
        .chain((2..).map(|number| format!("{wanted} {number}.{extension}")))
        .find(|name| !taken.contains(&name.to_lowercase()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_name_gets_a_number() {
        let taken = HashSet::from(["plan.excalidraw".to_owned(), "plan 2.excalidraw".to_owned()]);

        assert_eq!(free(&taken, "Plan", "excalidraw"), "Plan 3.excalidraw");
        assert_eq!(free(&taken, "Plan", "txt"), "Plan.txt");
    }
}
