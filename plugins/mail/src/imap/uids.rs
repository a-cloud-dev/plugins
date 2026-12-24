use super::command::SeqSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    first: u32,
    count: u32,
    before: u32,
}

impl Run {
    fn last(self) -> u32 {
        self.first + self.count - 1
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Uids(Vec<Run>);

impl Uids {
    pub fn read(text: &str) -> Self {
        let mut all = Self::default();
        all.extend(text);
        all
    }

    pub fn extend(&mut self, text: &str) {
        for part in text.split(',').filter(|part| !part.is_empty()) {
            let (first, last) = part.split_once(':').unwrap_or((part, part));
            if let (Ok(first), Ok(last)) = (first.parse(), last.parse()) {
                self.push(first, last);
            }
        }
    }

    fn push(&mut self, first: u32, last: u32) {
        let first = first.max(self.last().map_or(1, |last| last + 1));
        if first > last {
            return;
        }
        let (count, before) = (last - first + 1, self.count());
        match self.0.last_mut() {
            Some(run) if run.last() + 1 == first => run.count += count,
            _ => self.0.push(Run {
                first,
                count,
                before,
            }),
        }
    }

    pub fn count(&self) -> u32 {
        self.0.last().map_or(0, |run| run.before + run.count)
    }

    pub fn last(&self) -> Option<u32> {
        self.0.last().map(|run| run.last())
    }

    pub fn seq_of(&self, uid: i64) -> Option<u32> {
        let uid = u32::try_from(uid).ok()?;
        let after = self.0.partition_point(|run| run.first <= uid);
        let run = self.0.get(after.checked_sub(1)?)?;
        (uid <= run.last()).then(|| run.before + uid - run.first + 1)
    }

    pub fn within_uids(&self, set: &SeqSet) -> Vec<i64> {
        let star = u64::from(self.last().unwrap_or(0));
        let mut found = Vec::new();
        for (low, high) in set.resolve(star) {
            let from = self.0.partition_point(|run| u64::from(run.last()) < low);
            for run in &self.0[from..] {
                let first = u64::from(run.first).max(low);
                let last = u64::from(run.last()).min(high);
                if first > last {
                    break;
                }
                found.extend((first..=last).filter_map(|uid| i64::try_from(uid).ok()));
            }
        }
        found
    }

    pub fn within_seqs(&self, set: &SeqSet) -> Vec<i64> {
        let mut found = Vec::new();
        for (low, high) in set.resolve(u64::from(self.count())) {
            let ends = |run: &Run| u64::from(run.before + run.count);
            let from = self.0.partition_point(|run| ends(run) < low);
            for run in &self.0[from..] {
                let first = low.max(u64::from(run.before) + 1);
                let last = high.min(ends(run));
                if first > last {
                    break;
                }
                let uid = |seq: u64| u64::from(run.first) + seq - u64::from(run.before) - 1;
                found.extend((first..=last).filter_map(|seq| i64::try_from(uid(seq)).ok()));
            }
        }
        found
    }

    pub fn all(&self) -> Vec<i64> {
        let runs = self.0.iter();
        runs.flat_map(|run| i64::from(run.first)..=i64::from(run.last()))
            .collect()
    }

    pub fn remove(&mut self, gone: &[i64]) -> Vec<u32> {
        let mut found: Vec<(u32, u32)> = gone
            .iter()
            .filter_map(|uid| self.seq_of(*uid).zip(u32::try_from(*uid).ok()))
            .collect();
        found.sort_unstable();
        found.dedup();
        let mut left = Self::default();
        let mut out = found.iter().map(|(_, uid)| *uid).peekable();
        for run in &self.0 {
            let mut first = run.first;
            while let Some(uid) = out.next_if(|uid| *uid <= run.last()) {
                if uid > first {
                    left.push(first, uid - 1);
                }
                first = uid + 1;
            }
            left.push(first, run.last());
        }
        self.0 = left.0;
        let earlier = 0..;
        found
            .into_iter()
            .zip(earlier)
            .map(|((seq, _), removed)| seq - removed)
            .collect()
    }
}

pub fn set_text(uids: &[i64]) -> String {
    let mut sorted = uids.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut parts: Vec<String> = Vec::new();
    for run in sorted.chunk_by(|one, next| one + 1 == *next) {
        parts.push(match run {
            [single] => single.to_string(),
            _ => format!("{}:{}", run[0], run[run.len() - 1]),
        });
    }
    parts.join(",")
}

#[cfg(test)]
mod tests {
    use super::{Uids, set_text};
    use crate::imap::command::SeqSet;

    fn set(text: &str) -> SeqSet {
        SeqSet::parse(text, 100).unwrap()
    }

    #[test]
    fn numbers_and_ids_find_each_other() {
        let uids = Uids::read("3:5,9,20:22");
        assert_eq!((uids.count(), uids.last()), (7, Some(22)));
        assert_eq!(uids.all(), [3, 4, 5, 9, 20, 21, 22]);
        assert_eq!(uids.seq_of(9), Some(4));
        assert_eq!(uids.seq_of(10), None);
        assert_eq!(uids.seq_of(2), None);
        assert_eq!(uids.within_seqs(&set("2,4:5,*")), [4, 9, 20, 22]);
        assert_eq!(uids.within_uids(&set("5:20")), [5, 9, 20]);
        assert_eq!(uids.within_uids(&set("40:*")), [22]);
        assert_eq!(uids.within_seqs(&set("9:12")), Vec::<i64>::new());
    }

    #[test]
    fn what_goes_is_told_one_after_the_other() {
        let mut uids = Uids::read("3:5,9,20:22");
        assert_eq!(uids.remove(&[20, 4, 7, 4, 3]), [1, 1, 3]);
        assert_eq!(uids.all(), [5, 9, 21, 22]);
        uids.extend("22:24");
        assert_eq!(uids.count(), 6);
        assert_eq!(set_text(&[9, 3, 4, 5, 5]), "3:5,9");
    }
}
