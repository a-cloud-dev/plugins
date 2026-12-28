use std::borrow::Cow;

use gridcraft_xlsx::{Format, decrypt, sniff};

pub(crate) fn unlocked<'a>(bytes: &'a [u8], password: Option<&str>) -> Cow<'a, [u8]> {
    let locked = password.filter(|_| sniff(bytes) == Format::Encrypted);
    let plain = locked.and_then(|password| decrypt(bytes, password).ok());
    plain
        .filter(|plain| sniff(plain) != Format::Encrypted)
        .map_or(Cow::Borrowed(bytes), Cow::Owned)
}
