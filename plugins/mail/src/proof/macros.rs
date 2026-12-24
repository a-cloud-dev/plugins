use std::net::IpAddr;

pub struct Known<'a> {
    pub sender: &'a str,
    pub domain: &'a str,
    pub helo: &'a str,
    pub ip: IpAddr,
}

const LONGEST: usize = 253;

fn dotted(ip: IpAddr) -> String {
    match ip {
        IpAddr::V4(ip) => ip.to_string(),
        IpAddr::V6(ip) => {
            let digits = ip
                .octets()
                .into_iter()
                .flat_map(|byte| [byte >> 4, byte & 15]);
            let digits: Vec<String> = digits.map(|digit| format!("{digit:x}")).collect();
            digits.join(".")
        }
    }
}

impl Known<'_> {
    fn value(&self, letter: char) -> Option<String> {
        let (local, host) = self.sender.rsplit_once('@').unwrap_or(("postmaster", ""));
        Some(match letter.to_ascii_lowercase() {
            's' => self.sender.to_owned(),
            'l' => local.to_owned(),
            'o' => host.to_owned(),
            'd' => self.domain.to_owned(),
            'i' => dotted(self.ip),
            'h' => self.helo.to_owned(),
            'v' => if self.ip.is_ipv4() { "in-addr" } else { "ip6" }.to_owned(),
            'p' => "unknown".to_owned(),
            _ => return None,
        })
    }

    fn filled(&self, inside: &str) -> Option<String> {
        let mut letters = inside.chars();
        let value = self.value(letters.next()?)?;
        let rest = letters.as_str();
        let end = rest
            .find(|one: char| !one.is_ascii_digit())
            .unwrap_or(rest.len());
        let count = match &rest[..end] {
            "" => usize::MAX,
            digits => digits.parse().ok().filter(|count| *count > 0)?,
        };
        let marks = &rest[end..];
        let (is_turned, marks) = match marks.strip_prefix(['r', 'R']) {
            Some(marks) => (true, marks),
            None => (false, marks),
        };
        if !marks.chars().all(|mark| ".-+,/_=".contains(mark)) {
            return None;
        }
        let marks = if marks.is_empty() { "." } else { marks };
        let mut parts: Vec<&str> = value.split(|one| marks.contains(one)).collect();
        if is_turned {
            parts.reverse();
        }
        let skipped = parts.len().saturating_sub(count);
        Some(parts[skipped..].join("."))
    }

    pub fn spread(&self, text: &str) -> Option<String> {
        let mut out = String::new();
        let mut rest = text;
        while let Some(at) = rest.find('%') {
            out.push_str(&rest[..at]);
            let after = &rest[at + 1..];
            let used = match after.chars().next()? {
                '%' => {
                    out.push('%');
                    1
                }
                '_' => {
                    out.push(' ');
                    1
                }
                '-' => {
                    out.push_str("%20");
                    1
                }
                '{' => {
                    let end = after.find('}')?;
                    out.push_str(&self.filled(&after[1..end])?);
                    end + 1
                }
                _ => return None,
            };
            rest = &after[used..];
        }
        out.push_str(rest);
        while out.len() > LONGEST {
            let (_, shorter) = out.split_once('.')?;
            out = shorter.to_owned();
        }
        Some(out.trim_end_matches('.').to_ascii_lowercase())
    }
}
