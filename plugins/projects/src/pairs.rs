const ARROW: &str = " → ";

pub fn spelled(text: &str) -> String {
    let parts = ["→", "->"]
        .iter()
        .filter_map(|arrow| text.split_once(arrow))
        .min_by_key(|(first, _)| first.len());
    let Some((first, second)) = parts else {
        return text.trim().to_owned();
    };
    match (first.trim(), second.trim()) {
        (first, "") => first.to_owned(),
        ("", second) => second.to_owned(),
        (first, second) => format!("{first}{ARROW}{second}"),
    }
}

pub fn first(option: &str) -> &str {
    option.split_once(ARROW).map_or(option, |(first, _)| first)
}

pub fn grouped(options: Vec<String>) -> Vec<String> {
    let mut firsts: Vec<String> = Vec::new();
    for option in &options {
        let first = first(option);
        if !firsts.iter().any(|held| held == first) {
            firsts.push(first.to_owned());
        }
    }
    let mut kept = Vec::new();
    for one in firsts {
        let below = options
            .iter()
            .filter(|option| **option != one && first(option) == one);
        let below: Vec<String> = below.cloned().collect();
        kept.push(one);
        kept.extend(below);
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pair_is_read_in_every_spelling() {
        assert_eq!(spelled(" Engine->Pump "), "Engine → Pump");
        assert_eq!(spelled("Engine →  Pump -> small"), "Engine → Pump -> small");
        assert_eq!(spelled("Engine -> "), "Engine");
        assert_eq!(spelled("→ Pump"), "Pump");
        assert_eq!(spelled("Engine"), "Engine");
        assert_eq!(first("Engine → Pump"), "Engine");
    }

    #[test]
    fn what_belongs_together_stands_together() {
        let given = ["Hull → Keel", "Engine", "Hull → Rib", "Engine → Pump"];
        let kept = grouped(given.map(str::to_owned).to_vec());
        let wanted = [
            "Hull",
            "Hull → Keel",
            "Hull → Rib",
            "Engine",
            "Engine → Pump",
        ];
        assert_eq!(kept, wanted);
    }
}
