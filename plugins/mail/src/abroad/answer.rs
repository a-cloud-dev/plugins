use std::time::Duration;

use acloud::prelude::*;

use crate::wire::{Next, Stream, Way};

const LONGEST_LINE: usize = 2048;
const MOST_LINES: usize = 100;
const LONGEST_REASON: usize = 400;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    Taken,
    Later(String),
    Never(String),
}

pub struct Answer {
    pub code: u16,
    pub lines: Vec<String>,
}

impl Answer {
    pub fn is_good(&self) -> bool {
        (200..400).contains(&self.code)
    }

    pub fn fate(&self) -> Fate {
        let words = self.lines.join(" ");
        let reason: String = format!("{} {words}", self.code)
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .take(LONGEST_REASON)
            .collect();
        match self.code {
            200..400 => Fate::Taken,
            500..600 => Fate::Never(reason),
            _ => Fate::Later(reason),
        }
    }

    pub fn offers(&self, wanted: &str) -> Option<&str> {
        self.lines.iter().skip(1).find_map(|line| {
            let (name, value) = line.split_once(' ').unwrap_or((line, ""));
            name.eq_ignore_ascii_case(wanted).then_some(value.trim())
        })
    }
}

fn gone(reason: &str) -> Fate {
    Fate::Later(reason.to_owned())
}

pub async fn answer<W: Way>(stream: &mut Stream<W>, wait: Duration) -> Result<Answer, Fate> {
    let mut lines = Vec::new();
    loop {
        let found = stream.line(LONGEST_LINE, wait).await;
        let line = match found {
            Ok(Next::Found(line)) => String::from_utf8_lossy(&line).trim_end().to_owned(),
            Ok(Next::TooLong) => return Err(gone("the other server answered without an end")),
            Ok(Next::Late) => return Err(gone("the other server did not answer in time")),
            Ok(Next::Gone) | Err(_) => return Err(gone("the connection broke off")),
        };
        let code = line.get(..3).and_then(|code| code.parse::<u16>().ok());
        let Some(code) = code.filter(|code| (200..600).contains(code)) else {
            return Err(gone("the other server does not speak SMTP"));
        };
        lines.push(line.get(4..).unwrap_or_default().trim().to_owned());
        if line.as_bytes().get(3) != Some(&b'-') {
            return Ok(Answer { code, lines });
        }
        if lines.len() >= MOST_LINES {
            return Err(gone("the other server answered without an end"));
        }
    }
}
