use acloud::prelude::*;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub code: u16,
    pub text: String,
}

impl Reply {
    pub fn new(code: u16, text: &str) -> Self {
        Self {
            code,
            text: text.to_owned(),
        }
    }

    pub fn line(&self) -> String {
        let text: String = self
            .text
            .chars()
            .map(|c| {
                if c.is_control() || !c.is_ascii() {
                    ' '
                } else {
                    c
                }
            })
            .collect();
        format!("{} {text}\r\n", self.code)
    }

    pub fn ok() -> Self {
        Self::new(250, "2.0.0 OK")
    }

    pub fn order() -> Self {
        Self::new(503, "5.5.1 Bad sequence of commands")
    }

    pub fn syntax() -> Self {
        Self::new(501, "5.5.4 Syntax error in parameters or arguments")
    }

    pub fn later() -> Self {
        Self::new(451, "4.3.0 Local error in processing, try again later")
    }

    pub fn too_big() -> Self {
        Self::new(552, "5.3.4 Message size exceeds the limit")
    }
}

pub fn lines(code: u16, all: &[String]) -> String {
    let last = all.len().saturating_sub(1);
    all.iter()
        .enumerate()
        .map(|(index, line)| {
            let mark = if index == last { ' ' } else { '-' };
            format!("{code}{mark}{line}\r\n")
        })
        .collect()
}
