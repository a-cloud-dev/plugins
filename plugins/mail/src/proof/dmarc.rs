use super::tags::Tags;
use super::{Names, Outcome, Wish, is_beneath};

const MOST_LABELS: usize = 8;

pub struct Rule {
    pub wish: Wish,
    pub organization: String,
    is_strict_spf: bool,
    is_strict_dkim: bool,
}

struct Found {
    domain: String,
    tags: Tags,
}

fn steps(domain: &str) -> Vec<String> {
    let labels: Vec<&str> = domain.split('.').collect();
    let mut all = vec![domain.to_owned()];
    let next = labels.len().saturating_sub(MOST_LABELS - 1).max(1);
    all.extend((next..labels.len()).map(|at| labels[at..].join(".")));
    all
}

fn wish(tags: &Tags, is_own: bool) -> Wish {
    let said = match is_own {
        true => tags.get("p"),
        false => tags.get("sp").or_else(|| tags.get("p")),
    };
    let is_test = tags
        .get("t")
        .is_some_and(|test| test.eq_ignore_ascii_case("y"))
        || tags.get("pct") == Some("0");
    match said.unwrap_or_default().to_ascii_lowercase().as_str() {
        "reject" if is_test => Wish::Quarantine,
        "reject" => Wish::Reject,
        "quarantine" if !is_test => Wish::Quarantine,
        _ => Wish::Nothing,
    }
}

fn organization(domain: &str, all: &[Found]) -> String {
    let is_psd = |one: &Found, word: &str| one.tags.get("psd") == Some(word);
    if let Some(found) = all.iter().find(|one| is_psd(one, "n")) {
        return found.domain.clone();
    }
    let above = all
        .iter()
        .find(|one| is_psd(one, "y") && one.domain != domain);
    if let Some(above) = above {
        let steps = steps(domain);
        let below = steps.iter().rfind(|one| {
            one.strip_suffix(&above.domain)
                .is_some_and(|rest| rest.ends_with('.'))
        });
        return below.cloned().unwrap_or_else(|| domain.to_owned());
    }
    all.last().map_or(domain, |found| &found.domain).to_owned()
}

pub async fn find<N: Names>(names: &N, domain: &str) -> acloud::Result<Option<Rule>> {
    let mut all: Vec<Found> = Vec::new();
    for step in steps(domain) {
        let texts = names.txt(&format!("_dmarc.{step}")).await?;
        let mut records = texts.iter().filter_map(|text| {
            let tags = Tags::read(text)?;
            (tags.is_first("v") && tags.get("v") == Some("DMARC1")).then_some(tags)
        });
        if let (Some(tags), None) = (records.next(), records.next()) {
            let is_end = tags.get("psd").is_some_and(|psd| psd == "y" || psd == "n");
            all.push(Found { domain: step, tags });
            if is_end {
                break;
            }
        }
    }
    let organization = organization(domain, &all);
    let own = all.iter().find(|one| one.domain == domain);
    let of_all = || all.iter().find(|one| one.domain == organization);
    let Some(found) = own.or_else(of_all).or(all.last()) else {
        return Ok(None);
    };
    let is_strict = |name: &str| found.tags.get(name).is_some_and(|how| how == "s");
    Ok(Some(Rule {
        wish: wish(&found.tags, found.domain == domain),
        is_strict_spf: is_strict("aspf"),
        is_strict_dkim: is_strict("adkim"),
        organization,
    }))
}

impl Rule {
    fn is_same(&self, one: &str, other: &str, is_strict: bool) -> bool {
        one == other
            || (!is_strict
                && is_beneath(one, &self.organization)
                && is_beneath(other, &self.organization))
    }

    pub fn judge(&self, from: &str, mailed: Option<&str>, signed: &[&str]) -> Outcome {
        let is_mailed = mailed.is_some_and(|one| self.is_same(one, from, self.is_strict_spf));
        let mut signed = signed.iter();
        match is_mailed || signed.any(|one| self.is_same(one, from, self.is_strict_dkim)) {
            true => Outcome::Pass,
            false => Outcome::Fail,
        }
    }
}
