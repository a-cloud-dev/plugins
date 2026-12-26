use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};

const ROOT: &str = "/remote.php/dav/addressbooks/users/";
const SEGMENT: AsciiSet = NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

pub fn encode_segment(out: &mut String, segment: &str) {
    out.extend(utf8_percent_encode(segment, &SEGMENT));
}

pub fn principal(account: &str) -> String {
    let mut href = String::from("/remote.php/dav/principals/users/");
    encode_segment(&mut href, account);
    href.push('/');
    href
}

pub fn home(account: &str) -> String {
    let mut href = String::from(ROOT);
    encode_segment(&mut href, account);
    href.push('/');
    href
}

pub fn parts(path: &str) -> Option<Vec<String>> {
    let rest = path.strip_prefix(ROOT)?;
    Some(
        rest.split('/')
            .filter(|part| !part.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

pub fn parts_of_href(href: &str) -> Option<Vec<String>> {
    let path = match href.split_once("://") {
        Some((_, rest)) => &rest[rest.find('/')?..],
        None => href,
    };
    let rest = path.strip_prefix(ROOT)?;
    rest.split('/')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let decoded = percent_decode_str(part).decode_utf8().ok()?;
            Some(decoded.into_owned())
        })
        .collect()
}
