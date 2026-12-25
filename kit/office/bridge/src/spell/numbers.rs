const DIGITS: [&str; 46] = [
    "hundert",
    "tausend",
    "zwanzig",
    "dreißig",
    "vierzig",
    "fünfzig",
    "sechzig",
    "siebzig",
    "achtzig",
    "neunzig",
    "dreizehn",
    "vierzehn",
    "fünfzehn",
    "sechzehn",
    "siebzehn",
    "achtzehn",
    "neunzehn",
    "zwölf",
    "sieben",
    "sechs",
    "zwei",
    "drei",
    "vier",
    "fünf",
    "acht",
    "neun",
    "zehn",
    "eins",
    "eine",
    "ein",
    "elf",
    "und",
    "erst",
    "zweit",
    "dritt",
    "viert",
    "fünft",
    "sechst",
    "siebt",
    "acht",
    "neunt",
    "zehnt",
    "elft",
    "zwölft",
    "hundertst",
    "tausendst",
];
const TAILS: [&str; 24] = [
    "", "e", "en", "er", "es", "em", "t", "te", "ten", "ter", "tes", "tem", "st", "ste", "sten",
    "ster", "stes", "mal", "fach", "fache", "fachen", "stel", "tel", "ens",
];

pub fn counted(word: &str) -> bool {
    let mut rest = word;
    let mut parts = 0;
    while let Some(next) = DIGITS.iter().find_map(|part| rest.strip_prefix(part)) {
        rest = next;
        parts += 1;
    }
    let years = rest.strip_prefix("jährig").unwrap_or(rest);
    parts >= 2 && !word.starts_with("und") && TAILS.contains(&years)
}
