const OF_TEXT: u64 = 14;
const OF_PACKED: u64 = 4;
const OF_UNPACKED: u64 = 5;
const OF_PLAIN: u64 = 2;
const OF_FILE: u64 = 20;
const A_REQUEST: u64 = 90_000;
const A_PART: u64 = 50_000;

pub struct Effort(u64);

pub enum Kind {
    Text,
    Packed(u64),
    Plain,
}

pub fn of(size: u64, kind: &Kind) -> u64 {
    let work = match kind {
        Kind::Text => (size / 1_000).saturating_mul(OF_TEXT),
        Kind::Plain => (size / 1_000).saturating_mul(OF_PLAIN),
        Kind::Packed(packed) => {
            let read = (packed / 1_000).saturating_mul(OF_PACKED);
            read.saturating_add((size / 1_000).saturating_mul(OF_UNPACKED))
        }
    };
    work.saturating_add(OF_FILE)
}

impl Effort {
    pub fn whole() -> Self {
        Self(A_REQUEST)
    }

    pub fn part() -> Self {
        Self(A_PART)
    }

    pub fn spend(&mut self, cost: u64) -> bool {
        let left = self.0.checked_sub(cost);
        self.0 = left.unwrap_or(self.0);
        left.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_request_can_do_is_not_promised_twice() {
        let mut effort = Effort::whole();
        let texts = of(5_000_000, &Kind::Text);
        assert!(effort.spend(texts));
        assert!(!effort.spend(texts));
        assert!(effort.spend(of(1_000_000, &Kind::Packed(100))));
        assert!(!Effort::part().spend(of(9_000_000, &Kind::Packed(8_000_000))));
        assert!(Effort::part().spend(of(20_000_000, &Kind::Plain)));
    }
}
