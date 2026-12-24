use super::super::command::{Command, SeqSet};
use super::super::reply::Reply;
use super::super::utf7;
use super::boxes_or_names;
use super::fetch::{parse_fetch, parse_store};
use super::lex::Tok;
use super::search::parse_search;

const MOST_RANGES: usize = 1000;
const MOST_FLAGS: usize = 100;
const LONGEST_FLAG: usize = 128;

pub struct Args<'a> {
    pub toks: &'a [Tok],
    pub pos: usize,
}

pub type Parsed<T> = Result<T, Reply>;

pub fn bad<T>(text: &str) -> Parsed<T> {
    Err(Reply::bad(text))
}

impl<'a> Args<'a> {
    pub fn peek(&self) -> Option<&'a Tok> {
        self.toks.get(self.pos)
    }

    pub fn next_tok(&mut self) -> Option<&'a Tok> {
        let tok = self.toks.get(self.pos);
        self.pos += 1;
        tok
    }

    pub fn at_end(&self) -> bool {
        self.pos >= self.toks.len()
    }

    pub fn finish(&self) -> Parsed<()> {
        if self.at_end() {
            Ok(())
        } else {
            bad("unexpected arguments")
        }
    }

    pub fn astring_bytes(&mut self) -> Parsed<Vec<u8>> {
        match self.next_tok() {
            Some(Tok::Atom(text) | Tok::Quoted(text)) => Ok(text.clone().into_bytes()),
            Some(Tok::Literal(bytes)) => Ok(bytes.clone()),
            _ => bad("a string is expected"),
        }
    }

    pub fn astring(&mut self) -> Parsed<String> {
        let bytes = self.astring_bytes()?;
        if bytes.contains(&0) {
            return bad("NUL in argument");
        }
        String::from_utf8(bytes).or_else(|_| bad("argument is not UTF-8"))
    }

    pub fn atom(&mut self) -> Parsed<&'a str> {
        match self.next_tok() {
            Some(Tok::Atom(text)) => Ok(text),
            _ => bad("an atom is expected"),
        }
    }

    pub fn mailbox(&mut self) -> Parsed<String> {
        let raw = self.astring()?;
        if raw.eq_ignore_ascii_case("INBOX") {
            return Ok("INBOX".to_owned());
        }
        utf7::decode(&raw).map_or_else(|| bad("invalid mailbox name"), Ok)
    }

    pub fn number(&mut self) -> Parsed<u64> {
        let text = self.atom()?;
        if text.len() > 20 || text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
            return bad("a number is expected");
        }
        text.parse().or_else(|_| bad("number out of range"))
    }

    pub fn open(&mut self) -> Parsed<()> {
        match self.next_tok() {
            Some(Tok::Open) => Ok(()),
            _ => bad("( is expected"),
        }
    }

    pub fn eat_open(&mut self) -> bool {
        if matches!(self.peek(), Some(Tok::Open)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    pub fn eat_close(&mut self) -> bool {
        if matches!(self.peek(), Some(Tok::Close)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    pub fn set(&mut self) -> Parsed<SeqSet> {
        let text = self.atom()?;
        SeqSet::parse(text, MOST_RANGES).map_or_else(|| bad("invalid sequence set"), Ok)
    }

    pub fn flags(&mut self, parenthesised: bool) -> Parsed<Vec<String>> {
        if parenthesised {
            self.open()?;
        }
        let mut flags = Vec::new();
        loop {
            if parenthesised && self.eat_close() {
                break;
            }
            let Some(Tok::Atom(text)) = self.peek() else {
                if parenthesised {
                    return bad("invalid flag list");
                }
                break;
            };
            self.pos += 1;
            if flags.len() >= MOST_FLAGS {
                return bad("too many flags");
            }
            flags.push(check_flag(text, LONGEST_FLAG)?);
        }
        Ok(flags)
    }
}

pub fn check_flag(text: &str, max_bytes: usize) -> Parsed<String> {
    if let Some(system) = text.strip_prefix('\\') {
        return match system.to_ascii_lowercase().as_str() {
            "seen" => Ok("\\Seen".to_owned()),
            "answered" => Ok("\\Answered".to_owned()),
            "flagged" => Ok("\\Flagged".to_owned()),
            "deleted" => Ok("\\Deleted".to_owned()),
            "draft" => Ok("\\Draft".to_owned()),
            "recent" => bad("\\Recent cannot be set"),
            _ => bad("unknown system flag"),
        };
    }
    let is_atom = !text.is_empty()
        && text.len() <= max_bytes
        && text.bytes().all(|b| {
            b.is_ascii_graphic()
                && !matches!(b, b'(' | b')' | b'{' | b'%' | b'*' | b'"' | b'\\' | b']')
        });
    if is_atom {
        Ok(text.to_owned())
    } else {
        bad("invalid keyword")
    }
}

fn no_args(args: &Args<'_>, command: Command) -> Parsed<Command> {
    args.finish()?;
    Ok(command)
}

fn parse_uid_command(name: &str, args: &mut Args<'_>) -> Parsed<Command> {
    match name {
        "FETCH" => parse_fetch(args, true),
        "STORE" => parse_store(args, true),
        "SEARCH" => parse_search(args, true),
        "COPY" | "MOVE" => {
            let set = args.set()?;
            let mailbox = args.mailbox()?;
            args.finish()?;
            Ok(if name == "COPY" {
                Command::Copy {
                    uid: true,
                    set,
                    mailbox,
                }
            } else {
                Command::Move {
                    uid: true,
                    set,
                    mailbox,
                }
            })
        }
        "EXPUNGE" => {
            let set = args.set()?;
            args.finish()?;
            Ok(Command::Expunge { uids: Some(set) })
        }
        _ => bad("unknown UID command"),
    }
}

pub fn parse_command(tokens: &[Tok]) -> Parsed<Command> {
    let Some(Tok::Atom(name)) = tokens.first() else {
        return bad("a command is expected");
    };
    let name = name.to_ascii_uppercase();
    let mut args = Args {
        toks: tokens,
        pos: 1,
    };
    match name.as_str() {
        "CAPABILITY" => no_args(&args, Command::Capability),
        "NOOP" => no_args(&args, Command::Noop),
        "LOGOUT" => no_args(&args, Command::Logout),
        "STARTTLS" => no_args(&args, Command::StartTls),
        "CHECK" => no_args(&args, Command::Check),
        "IDLE" => no_args(&args, Command::Idle),
        "CLOSE" => no_args(&args, Command::Close),
        "UNSELECT" => no_args(&args, Command::Unselect),
        "NAMESPACE" => no_args(&args, Command::Namespace),
        "EXPUNGE" => no_args(&args, Command::Expunge { uids: None }),
        "FETCH" => parse_fetch(&mut args, false),
        "STORE" => parse_store(&mut args, false),
        "SEARCH" => parse_search(&mut args, false),
        "COPY" | "MOVE" => {
            let set = args.set()?;
            let mailbox = args.mailbox()?;
            args.finish()?;
            Ok(if name == "COPY" {
                Command::Copy {
                    uid: false,
                    set,
                    mailbox,
                }
            } else {
                Command::Move {
                    uid: false,
                    set,
                    mailbox,
                }
            })
        }
        "UID" => {
            let inner = args.atom()?.to_ascii_uppercase();
            parse_uid_command(&inner, &mut args)
        }
        other => boxes_or_names(other, &mut args),
    }
}
