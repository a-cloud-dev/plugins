use acloud::prelude::*;

const LONGEST_APP: usize = 64;
const LONGEST_KEY: usize = 200;

fn is_app(app: &str) -> bool {
    let fits = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    !app.is_empty() && app.len() <= LONGEST_APP && app.bytes().all(fits)
}

fn is_key(key: &str) -> bool {
    let fits = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.:".contains(&byte);
    !key.is_empty() && key.len() <= LONGEST_KEY && key.bytes().all(fits)
}

pub fn is_said_by(app: &str) -> Result<()> {
    if acloud::caller()?.as_deref() == Some(app) {
        Ok(())
    } else {
        Err(Error::denied())
    }
}

pub fn uid(app: &str, key: &str) -> Result<String> {
    if !is_app(app) || !is_key(key) {
        return Err(Error::invalid("the app or its key cannot be used"));
    }
    Ok(format!("{key}@{app}"))
}

pub fn of(app: &str, uid: &str) -> Option<String> {
    let key = uid.strip_suffix(app)?.strip_suffix('@')?;
    (is_app(app) && is_key(key)).then(|| key.to_owned())
}
