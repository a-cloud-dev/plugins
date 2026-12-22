const DIGITS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const BASE: usize = DIGITS.len();
pub const MAX_RANK_LENGTH: usize = 64;

fn digit(byte: Option<u8>) -> usize {
    byte.and_then(|b| DIGITS.iter().position(|d| *d == b))
        .unwrap_or(0)
}

pub fn between(before: Option<&str>, after: Option<&str>) -> String {
    let low = before.unwrap_or("").as_bytes();
    let high = after.map(str::as_bytes);
    let mut result = Vec::new();
    let mut index = 0;
    let mut open = high.is_some();
    loop {
        let lo = digit(low.get(index).copied());
        let hi = if open {
            high.map_or(BASE, |h| h.get(index).map_or(0, |b| digit(Some(*b))))
        } else {
            BASE
        };
        if hi > lo + 1 {
            result.push(DIGITS[(lo + hi) / 2]);
            break;
        }
        result.push(DIGITS[lo]);
        if hi > lo {
            open = false;
        }
        index += 1;
        if index > MAX_RANK_LENGTH {
            break;
        }
    }
    String::from_utf8_lossy(&result).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first() -> String {
        between(None, None)
    }

    #[test]
    fn a_rank_between_two_neighbours_sorts_between_them() {
        let a = first();
        let b = between(Some(&a), None);
        assert!(a < b);
        let mid = between(Some(&a), Some(&b));
        assert!(a < mid && mid < b);
        let mut low = a.clone();
        for _ in 0..40 {
            let next = between(Some(&low), Some(&b));
            assert!(low < next && next < b);
            low = next;
        }
        let top = between(None, Some(&a));
        assert!(top < a);
    }

    #[test]
    fn appending_many_ranks_keeps_the_order() {
        let mut last = first();
        for _ in 0..200 {
            let next = between(Some(&last), None);
            assert!(next > last);
            last = next;
        }
        assert!(last.len() < MAX_RANK_LENGTH);
    }

    #[test]
    fn prepending_many_ranks_keeps_the_order() {
        let mut head = first();
        for _ in 0..100 {
            let next = between(None, Some(&head));
            assert!(next < head);
            head = next;
        }
    }
}
