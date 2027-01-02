use std::collections::BTreeSet;

use acloud::prelude::*;

use crate::pdf;
use crate::queue::MOST_PAGES;

pub const MOST_SOURCES: usize = 20;
const MOST_RESULTS: usize = 50;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub id: i64,
    pub version: String,
}

#[data]
#[derive(Clone, Copy, Debug)]
pub struct Leaf {
    pub source: i64,
    pub page: i64,
    pub turns: i64,
}

#[data]
#[derive(Clone, Debug)]
pub struct Plan {
    pub sources: Vec<Source>,
    pub results: Vec<Vec<Leaf>>,
    pub folder: Option<String>,
    pub anyway: bool,
}

#[data]
pub struct Unlocking {
    pub version: String,
    pub password: String,
    pub folder: Option<String>,
    #[serde(default)]
    pub anyway: bool,
}

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Saved,
    Asks,
    Loses,
    Guarded,
    Locked,
    Changed,
    Large,
    Damaged,
    Partly,
    Short,
}

#[data]
#[derive(Clone, Debug, Default)]
pub struct Loss {
    pub signature: bool,
    pub files: Vec<String>,
    pub bookmarks: bool,
}

impl Loss {
    pub fn of(sources: &[pdf::Document], results: &[Vec<pdf::Leaf>]) -> Option<Self> {
        let pdf::Losses {
            files,
            has_bookmarks,
        } = pdf::losses(sources, results);
        let signature = sources.iter().any(pdf::Document::is_signed);
        (signature || has_bookmarks || !files.is_empty()).then_some(Self {
            signature,
            files,
            bookmarks: has_bookmarks,
        })
    }
}

#[data]
#[derive(Clone, Debug)]
pub struct Done {
    pub outcome: Outcome,
    pub replaced: bool,
    pub made: Vec<String>,
    pub loss: Option<Loss>,
}

impl From<Loss> for Done {
    fn from(loss: Loss) -> Self {
        Self {
            loss: Some(loss),
            ..Outcome::Loses.into()
        }
    }
}

impl From<Outcome> for Done {
    fn from(outcome: Outcome) -> Self {
        Self {
            outcome,
            replaced: false,
            made: Vec::new(),
            loss: None,
        }
    }
}

impl From<pdf::Trouble> for Outcome {
    fn from(trouble: pdf::Trouble) -> Self {
        match trouble {
            pdf::Trouble::Locked => Self::Locked,
            pdf::Trouble::Damaged => Self::Damaged,
            pdf::Trouble::TooLarge => Self::Large,
        }
    }
}

impl Plan {
    pub fn results(&self) -> Result<Vec<Vec<pdf::Leaf>>> {
        let unfit = || Error::invalid("these pages do not fit together");
        let ids: BTreeSet<i64> = self.sources.iter().map(|source| source.id).collect();
        let is_sound = ids.len() == self.sources.len()
            && (1..=MOST_SOURCES).contains(&ids.len())
            && (1..=MOST_RESULTS).contains(&self.results.len());
        if !is_sound {
            return Err(unfit());
        }
        let mut seen = BTreeSet::new();
        let mut made = Vec::with_capacity(self.results.len());
        for leaves in &self.results {
            let many = i64::try_from(leaves.len()).unwrap_or(i64::MAX);
            if !(1..=MOST_PAGES).contains(&many) {
                return Err(unfit());
            }
            let mut result = Vec::with_capacity(leaves.len());
            for Leaf {
                source,
                page,
                turns,
            } in leaves
            {
                if !seen.insert((*source, *page)) {
                    return Err(unfit());
                }
                result.push(pdf::Leaf {
                    source: usize::try_from(*source).map_err(|_| unfit())?,
                    page: usize::try_from(*page).map_err(|_| unfit())?,
                    turns: u8::try_from(turns.rem_euclid(4)).unwrap_or_default(),
                });
            }
            made.push(result);
        }
        Ok(made)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(sources: &[i64], results: &[&[(i64, i64)]]) -> Plan {
        let leaf = |(source, page): &(i64, i64)| Leaf {
            source: *source,
            page: *page,
            turns: 5,
        };
        let source = |id: &i64| Source {
            id: *id,
            version: String::new(),
        };
        Plan {
            sources: sources.iter().map(source).collect(),
            results: results
                .iter()
                .map(|leaves| leaves.iter().map(leaf).collect())
                .collect(),
            folder: None,
            anyway: false,
        }
    }

    #[test]
    fn a_page_stands_in_one_place_only_and_no_result_is_empty() {
        let good = plan(&[7, 8], &[&[(0, 1), (1, 0)], &[(0, 0)]]).results();
        assert_eq!(good.map(|made| made[0][0].turns).ok(), Some(1));

        let wrong: [Plan; 7] = [
            plan(&[], &[&[(0, 0)]]),
            plan(&[7], &[]),
            plan(&[7], &[&[(0, 0)], &[]]),
            plan(&[7], &[&[(0, 0)], &[(0, 0)]]),
            plan(&[7, 7], &[&[(0, 0)]]),
            plan(&[7], &[&[(-1, 0)]]),
            plan(&[7], &[&[(0, -1)]]),
        ];
        for one in wrong {
            assert!(one.results().is_err(), "{one:?}");
        }
        let many: Vec<(i64, i64)> = (0..=MOST_PAGES).map(|page| (0, page)).collect();
        assert!(plan(&[7], &[&many]).results().is_err());
    }
}
