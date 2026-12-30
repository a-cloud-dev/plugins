const FIRST: u8 = b'!';
const LAST: u8 = b'u';
const END: u8 = b'~';

pub fn unlettered(packed: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(packed.len() / 5 * 4 + 4);
    let mut group = [0_u8; 5];
    let mut filled = 0;
    for letter in packed.strip_prefix(b"<~").unwrap_or(packed) {
        match *letter {
            END => break,
            b'z' if filled == 0 => out.extend([0; 4]),
            FIRST..=LAST => {
                group[filled] = letter - FIRST;
                filled += 1;
                if filled == group.len() {
                    out.extend(bytes(&group)?);
                    filled = 0;
                }
            }
            0 | b'\t' | b'\n' | 12 | b'\r' | b' ' => {}
            _ => return None,
        }
    }
    if filled == 1 {
        return None;
    }
    if filled > 1 {
        group[filled..].fill(LAST - FIRST);
        out.extend(&bytes(&group)?[..filled - 1]);
    }
    Some(out)
}

fn bytes(group: &[u8; 5]) -> Option<[u8; 4]> {
    let whole = group
        .iter()
        .fold(0, |whole, digit| whole * 85 + u64::from(*digit));
    u32::try_from(whole).ok().map(u32::to_be_bytes)
}

#[cfg(test)]
mod tests {
    use super::unlettered;

    #[test]
    fn letters_become_the_bytes_they_stand_for() {
        let read = |packed: &[u8]| unlettered(packed);
        assert_eq!(
            read(b"87cURD]i,\"Ebo80~>").as_deref(),
            Some(&b"Hello World!"[..])
        );
        assert_eq!(
            read(b"<~87cUR D]i,\"\nEbo7~>").as_deref(),
            Some(&b"Hello World"[..])
        );
        assert_eq!(read(b"z~>").as_deref(), Some(&[0; 4][..]));
        assert_eq!(read(b"").as_deref(), Some(&[][..]));
    }

    #[test]
    fn broken_letters_are_refused() {
        for packed in [&b"87c{UR~>"[..], b"!~>", b"uuuuu~>", b"87z~>"] {
            assert_eq!(unlettered(packed), None);
        }
    }
}
