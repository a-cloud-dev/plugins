use chrono_tz::Tz;

const WINDOWS: &str = include_str!("windows_zones.txt");
const MOST_PARTS: usize = 3;

fn known(name: &str) -> Option<Tz> {
    name.parse().ok()
}

fn of_registry(name: &str) -> Option<Tz> {
    let parts: Vec<&str> = name.strip_prefix('/')?.split('/').collect();
    let first = parts.len().saturating_sub(MOST_PARTS);
    (first..parts.len()).find_map(|from| known(&parts[from..].join("/")))
}

fn of_windows(name: &str) -> Option<Tz> {
    WINDOWS
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(windows, _)| *windows == name)
        .and_then(|(_, zone)| known(zone))
}

pub fn zone(name: &str) -> Option<Tz> {
    let name = name.trim();
    known(name)
        .or_else(|| of_registry(name))
        .or_else(|| of_windows(name))
}
