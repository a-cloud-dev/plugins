#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    Number(u32),
    Star,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SeqSet(pub Vec<(Bound, Bound)>);

impl SeqSet {
    pub fn parse(text: &str, max_ranges: usize) -> Option<Self> {
        let mut ranges = Vec::new();
        for part in text.split(',') {
            if ranges.len() >= max_ranges {
                return None;
            }
            let (low, high) = match part.split_once(':') {
                Some((low, high)) => (bound(low)?, bound(high)?),
                None => {
                    let single = bound(part)?;
                    (single, single)
                }
            };
            ranges.push((low, high));
        }
        (!ranges.is_empty()).then_some(Self(ranges))
    }

    pub fn resolve(&self, star: u64) -> Vec<(u64, u64)> {
        let mut flat: Vec<(u64, u64)> = self
            .0
            .iter()
            .map(|(low, high)| {
                let value = |bound: &Bound| match bound {
                    Bound::Number(n) => u64::from(*n),
                    Bound::Star => star,
                };
                let (a, b) = (value(low), value(high));
                (a.min(b), a.max(b))
            })
            .collect();
        flat.sort_unstable();
        let mut merged: Vec<(u64, u64)> = Vec::with_capacity(flat.len());
        for (low, high) in flat {
            match merged.last_mut() {
                Some(last) if low <= last.1.saturating_add(1) => last.1 = last.1.max(high),
                _ => merged.push((low, high)),
            }
        }
        merged
    }
}

fn bound(text: &str) -> Option<Bound> {
    if text == "*" {
        return Some(Bound::Star);
    }
    if text.is_empty() || text.len() > 10 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let value: u32 = text.parse().ok()?;
    (value != 0).then_some(Bound::Number(value))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SectionSpec {
    Header,
    HeaderFields { names: Vec<String>, exclude: bool },
    Text,
    Mime,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Section {
    pub path: Vec<u32>,
    pub spec: Option<SectionSpec>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FetchItem {
    Flags,
    Uid,
    InternalDate,
    Size,
    Envelope,
    BodyStructure {
        extended: bool,
    },
    Section {
        section: Section,
        peek: bool,
        partial: Option<(u64, u64)>,
        legacy: Option<&'static str>,
    },
    ModSeq,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchKey {
    All,
    Flag(&'static str, bool),
    Keyword(String, bool),
    New,
    Old,
    Recent,
    Since(i64),
    Before(i64),
    On(i64),
    SentSince(i64),
    SentBefore(i64),
    SentOn(i64),
    Larger(u64),
    Smaller(u64),
    Header(String, String),
    Body(String),
    Text(String),
    Uid(SeqSet),
    Seq(SeqSet),
    ModSeq(u64),
    Not(Box<SearchKey>),
    Or(Box<SearchKey>, Box<SearchKey>),
    And(Vec<SearchKey>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchReturn {
    Min,
    Max,
    All,
    Count,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreMode {
    Replace,
    Add,
    Remove,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusItem {
    Messages,
    Recent,
    UidNext,
    UidValidity,
    Unseen,
    Deleted,
    Size,
    HighestModSeq,
    AppendLimit,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QResync {
    pub uidvalidity: u32,
    pub modseq: u64,
    pub known_uids: Option<SeqSet>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectParams {
    pub condstore: bool,
    pub qresync: Option<QResync>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListArgs {
    pub reference: String,
    pub patterns: Vec<String>,
    pub subscribed_only: bool,
    pub special_use_only: bool,
    pub return_subscribed: bool,
    pub return_children: bool,
    pub return_special_use: bool,
    pub return_status: Option<Vec<StatusItem>>,
    pub extended: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Capability,
    Noop,
    Logout,
    StartTls,
    Check,
    Login {
        user: String,
        secret: String,
    },
    Authenticate {
        mechanism: String,
        initial: Option<String>,
    },
    Enable(Vec<String>),
    Id(Option<Vec<(String, Option<String>)>>),
    Namespace,
    Select {
        mailbox: String,
        params: SelectParams,
        read_only: bool,
    },
    Create(String),
    Delete(String),
    Rename(String, String),
    Subscribe(String),
    Unsubscribe(String),
    List(ListArgs),
    Lsub {
        reference: String,
        pattern: String,
    },
    Status {
        mailbox: String,
        items: Vec<StatusItem>,
    },
    Append {
        mailbox: String,
        flags: Vec<String>,
        date: Option<i64>,
    },
    Idle,
    Close,
    Unselect,
    Expunge {
        uids: Option<SeqSet>,
    },
    Search {
        uid: bool,
        returns: Option<Vec<SearchReturn>>,
        key: SearchKey,
    },
    Fetch {
        uid: bool,
        set: SeqSet,
        items: Vec<FetchItem>,
        changed_since: Option<u64>,
        vanished: bool,
    },
    Store {
        uid: bool,
        set: SeqSet,
        mode: StoreMode,
        silent: bool,
        flags: Vec<String>,
        unchanged_since: Option<u64>,
    },
    Copy {
        uid: bool,
        set: SeqSet,
        mailbox: String,
    },
    Move {
        uid: bool,
        set: SeqSet,
        mailbox: String,
    },
}
