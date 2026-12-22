use std::collections::BTreeMap;

const NAME_LEN: usize = 36;

pub(crate) fn uuid_of(id: &str) -> String {
    let mut state = id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    let mut next = || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let (a, b) = (next(), next());
    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        a >> 32,
        (a >> 16) & 0xffff,
        a & 0xfff,
        0x8000 | (b >> 48) & 0x3fff,
        b & 0xffff_ffff_ffff
    )
}

fn replace_all(bytes: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(found) = bytes
        .get(at..)
        .and_then(|rest| rest.windows(from.len()).position(|w| w == from))
    {
        out.extend_from_slice(&bytes[at..at + found]);
        out.extend_from_slice(to);
        at += found + from.len();
    }
    out.extend_from_slice(&bytes[at..]);
    out
}

pub(crate) fn renamed(bytes: &[u8], ids: &BTreeMap<String, String>) -> Vec<u8> {
    let mut out = bytes.to_vec();
    for (id, engine) in ids {
        let ours = uuid_of(id);
        if engine.len() == NAME_LEN && ours.len() == NAME_LEN {
            out = replace_all(
                &out,
                format!("/NM ({engine})").as_bytes(),
                format!("/NM ({ours})").as_bytes(),
            );
        }
    }
    out
}
