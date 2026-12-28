use std::borrow::Cow;

use craft_offcrypto::{decrypt, encrypt, is_encrypted};

const LOCKABLE: [&str; 14] = [
    "docx", "docm", "dotx", "dotm", "xlsx", "xlsm", "xltx", "xltm", "pptx", "pptm", "potx", "potm",
    "ppsx", "ppsm",
];
const LONGEST: usize = 255;
const TWICE: &str = "the encrypted file is damaged (it holds another encrypted file)";

pub struct Lock {
    password: String,
}

fn opened(bytes: &[u8], password: Option<&str>) -> Result<Vec<u8>, String> {
    let plain = decrypt(bytes, password).map_err(|error| error.to_string())?;
    if is_encrypted(&plain) {
        return Err(TWICE.into());
    }
    Ok(plain)
}

impl Lock {
    pub fn with(password: &str) -> Self {
        Self {
            password: password.to_owned(),
        }
    }

    pub fn new(password: &str) -> Result<Self, String> {
        let length = password.encode_utf16().count();
        if !(1..=LONGEST).contains(&length) {
            return Err(format!("a password has 1 to {LONGEST} characters"));
        }
        Ok(Self::with(password))
    }

    pub fn password(&self) -> &str {
        &self.password
    }

    pub fn of<'a>(
        bytes: &'a [u8],
        password: Option<&str>,
    ) -> Result<(Cow<'a, [u8]>, Option<Self>), String> {
        if !is_encrypted(bytes) {
            return Ok((Cow::Borrowed(bytes), None));
        }
        let plain = opened(bytes, password)?;
        Ok((Cow::Owned(plain), password.map(Self::with)))
    }

    pub fn again<'a>(lock: Option<&Self>, bytes: &'a [u8]) -> Result<Cow<'a, [u8]>, String> {
        let password = lock.map(|lock| lock.password.as_str());
        Self::of(bytes, password).map(|(plain, _)| plain)
    }

    pub fn on(lock: Option<&Self>, name: &str, saved: Vec<u8>) -> Result<Vec<u8>, String> {
        let ending = name.rsplit('.').next().unwrap_or_default().to_lowercase();
        match lock.filter(|_| LOCKABLE.contains(&ending.as_str())) {
            Some(lock) => encrypt(&saved, &lock.password).map_err(|error| error.to_string()),
            None => Ok(saved),
        }
    }
}
