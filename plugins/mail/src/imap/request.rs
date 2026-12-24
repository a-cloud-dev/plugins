use std::time::Duration;

use super::read::{Budget, LexError, LineEnd, Tok, lex_line};
use super::reply::Reply;
use super::session::{Session, Stop};
use crate::gate::ports;
use crate::smtp::{LARGEST, PIECE, Pile};
use crate::wire::Next;
use crate::wire::packed::text_of;

const LONGEST_TAG: usize = 128;
const LONGEST: usize = 64 * 1024;
const LONGEST_FIRST: usize = 8 * 1024;
const LONGEST_ARGUMENT: usize = 8000;
const MOST_UNASKED: usize = 4096;
const DATA_WAIT: Duration = Duration::from_secs(120);

pub struct Request {
    pub tag: String,
    pub tokens: Vec<Tok>,
    pub pile: Pile,
}

type Failed = (Option<String>, Stop);

fn split_tag(line: &[u8]) -> Option<(String, &[u8])> {
    let end = line.iter().position(|byte| *byte == b' ')?;
    let is_tag = |byte: &u8| {
        byte.is_ascii_graphic()
            && !matches!(byte, b'(' | b')' | b'{' | b'%' | b'*' | b'"' | b'\\' | b'+')
    };
    let is_usable = end > 0 && end <= LONGEST_TAG && line[..end].iter().all(is_tag);
    is_usable.then(|| {
        let tag = String::from_utf8_lossy(&line[..end]).into_owned();
        (tag, &line[end + 1..])
    })
}

fn is_upload(tokens: &[Tok]) -> bool {
    tokens.len() > 1 && matches!(&tokens[0], Tok::Atom(name) if name.eq_ignore_ascii_case("APPEND"))
}

impl Session {
    pub(super) async fn plain_line(
        &mut self,
        most: usize,
        wait: Duration,
    ) -> Result<Vec<u8>, Stop> {
        match self.stream.line(most, wait).await? {
            Next::Found(mut line) => {
                line.pop();
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
                Ok(line)
            }
            Next::TooLong => Err(Stop::Bye("this line is too long")),
            Next::Late => Err(Stop::Bye("nothing was said for too long")),
            Next::Gone => Err(Stop::Gone),
        }
    }

    pub(super) async fn request(&mut self) -> Result<Request, Failed> {
        let most = match self.person {
            Some(_) => LONGEST,
            None => LONGEST_FIRST,
        };
        let line = self.plain_line(most, self.wait()).await;
        let line = line.map_err(|stop| (None, stop))?;
        let Some((tag, rest)) = split_tag(&line) else {
            return Err((None, Reply::bad("a tag is expected").into()));
        };
        let mut request = Request {
            tag,
            tokens: Vec::new(),
            pile: Pile::default(),
        };
        match self.arguments(&mut request, rest.to_vec(), most).await {
            Ok(()) => Ok(request),
            Err(stop) => Err((Some(request.tag), stop)),
        }
    }

    async fn arguments(
        &mut self,
        request: &mut Request,
        first: Vec<u8>,
        most: usize,
    ) -> Result<(), Stop> {
        let mut budget = Budget { remaining: most };
        let mut line = first;
        loop {
            let end = lex_line(&line, &mut request.tokens, &mut budget, LONGEST_ARGUMENT);
            let (len, is_asked) = match end {
                Ok(LineEnd::Complete) => return Ok(()),
                Ok(LineEnd::Literal { len, synchronising }) => (len, synchronising),
                Err(_) if line.ends_with(b"+}") => return Err(Stop::Bye("this cannot be read")),
                Err(LexError::TooBig) => {
                    return Err(Reply::no_code("LIMIT", "this command is too long").into());
                }
                Err(LexError::Bad(text)) => return Err(Reply::bad(text).into()),
            };
            self.literal(request, &mut budget, len, is_asked).await?;
            line = self.plain_line(most, DATA_WAIT).await?;
        }
    }

    async fn literal(
        &mut self,
        request: &mut Request,
        budget: &mut Budget,
        len: usize,
        is_asked: bool,
    ) -> Result<(), Stop> {
        let is_upload = self.person.is_some() && is_upload(&request.tokens);
        let refusal = if is_upload && request.tokens.contains(&Tok::Upload) {
            Some(Reply::bad("one message at a time"))
        } else if is_upload && len > LARGEST {
            Some(Reply::no_code("TOOBIG", "this message is too large"))
        } else if !is_asked && len > MOST_UNASKED {
            Some(Reply::bad("this literal is too large"))
        } else if !is_upload && budget.charge(len).is_err() {
            Some(Reply::no_code("LIMIT", "this command is too long"))
        } else {
            None
        };
        match refusal {
            Some(_) if !is_asked => return Err(Stop::Bye("this literal is too large")),
            Some(reply) => return Err(reply.into()),
            None => {}
        }
        if is_asked {
            self.stream.say("+ go ahead\r\n");
        }
        if is_upload {
            self.upload(&mut request.pile, len).await?;
            request.tokens.push(Tok::Upload);
            return Ok(());
        }
        let mut bytes = Vec::with_capacity(len);
        while bytes.len() < len {
            let some = self.some(len - bytes.len()).await?;
            bytes.extend(some);
        }
        request.tokens.push(Tok::Literal(bytes));
        Ok(())
    }

    async fn some(&mut self, most: usize) -> Result<Vec<u8>, Stop> {
        if self.stream.held().is_empty() {
            match self.stream.fill(DATA_WAIT).await? {
                Next::Found(()) => {}
                Next::Gone => return Err(Stop::Gone),
                _ => return Err(Stop::Bye("nothing was said for too long")),
            }
        }
        let held = self.stream.held();
        let some = held[..held.len().min(most)].to_vec();
        self.stream.used(some.len());
        Ok(some)
    }

    async fn upload(&mut self, pile: &mut Pile, len: usize) -> Result<(), Stop> {
        let mut left = len;
        let mut last = 0;
        while left > 0 {
            let some = self.some(left).await?;
            left -= some.len();
            for byte in some {
                if byte == b'\n' && last != b'\r' {
                    pile.open.push(b'\r');
                }
                pile.open.push(byte);
                last = byte;
            }
            while pile.open.len() >= PIECE {
                let rest = pile.open.split_off(PIECE);
                let full = std::mem::replace(&mut pile.open, rest);
                pile.pieces
                    .push(self.ask(ports::piece(text_of(&full))).await?);
            }
        }
        pile.size = len;
        Ok(())
    }
}
