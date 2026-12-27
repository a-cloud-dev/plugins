use super::super::command::{Command, SearchKey, SearchReturn, SeqSet};
use super::super::dates::parse_date;
use super::super::reply::Reply;
use super::args::{Args, Parsed, bad};
use super::lex::Tok;

const DEEPEST: usize = 32;
const MOST_KEYS: usize = 1000;

struct Search<'a, 'b> {
    args: &'b mut Args<'a>,
    charset_latin1: bool,
    criteria: usize,
}

fn decode(bytes: Vec<u8>, latin1: bool) -> Parsed<String> {
    if bytes.contains(&0) {
        return bad("NUL in search text");
    }
    if latin1 {
        return Ok(bytes.into_iter().map(char::from).collect());
    }
    String::from_utf8(bytes).or_else(|_| bad("search text is not UTF-8"))
}

impl Search<'_, '_> {
    fn text(&mut self) -> Parsed<String> {
        let bytes = self.args.astring_bytes()?;
        decode(bytes, self.charset_latin1)
    }

    fn date(&mut self) -> Parsed<i64> {
        let text = self.args.astring()?;
        parse_date(&text).map_or_else(|| bad("invalid date"), Ok)
    }

    fn key(&mut self, depth: usize) -> Parsed<SearchKey> {
        if depth > DEEPEST {
            return bad("search nested too deeply");
        }
        self.criteria += 1;
        if self.criteria > MOST_KEYS {
            return bad("too many search criteria");
        }
        match self.args.next_tok() {
            Some(Tok::Open) => {
                let mut keys = Vec::new();
                while !self.args.eat_close() {
                    if self.args.at_end() {
                        return bad(") is expected");
                    }
                    keys.push(self.key(depth + 1)?);
                }
                if keys.is_empty() {
                    bad("empty search group")
                } else {
                    Ok(SearchKey::And(keys))
                }
            }
            Some(Tok::Atom(word)) => self.word(word, depth),
            _ => bad("a search key is expected"),
        }
    }

    fn word(&mut self, word: &str, depth: usize) -> Parsed<SearchKey> {
        let upper = word.to_ascii_uppercase();
        let flag = |name: &'static str, on: bool| Ok(SearchKey::Flag(name, on));
        match upper.as_str() {
            "ALL" => Ok(SearchKey::All),
            "ANSWERED" => flag("answered", true),
            "UNANSWERED" => flag("answered", false),
            "DELETED" => flag("deleted", true),
            "UNDELETED" => flag("deleted", false),
            "DRAFT" => flag("draft", true),
            "UNDRAFT" => flag("draft", false),
            "FLAGGED" => flag("flagged", true),
            "UNFLAGGED" => flag("flagged", false),
            "SEEN" => flag("seen", true),
            "UNSEEN" => flag("seen", false),
            "NEW" => Ok(SearchKey::New),
            "OLD" => Ok(SearchKey::Old),
            "RECENT" => Ok(SearchKey::Recent),
            "KEYWORD" => Ok(SearchKey::Keyword(self.text()?, true)),
            "UNKEYWORD" => Ok(SearchKey::Keyword(self.text()?, false)),
            "SINCE" => Ok(SearchKey::Since(self.date()?)),
            "BEFORE" => Ok(SearchKey::Before(self.date()?)),
            "ON" => Ok(SearchKey::On(self.date()?)),
            "SENTSINCE" => Ok(SearchKey::SentSince(self.date()?)),
            "SENTBEFORE" => Ok(SearchKey::SentBefore(self.date()?)),
            "SENTON" => Ok(SearchKey::SentOn(self.date()?)),
            "LARGER" => Ok(SearchKey::Larger(self.args.number()?)),
            "SMALLER" => Ok(SearchKey::Smaller(self.args.number()?)),
            "FROM" | "TO" | "CC" | "BCC" | "SUBJECT" => {
                Ok(SearchKey::Header(upper.to_ascii_lowercase(), self.text()?))
            }
            "HEADER" => {
                let name = self.args.astring()?.to_ascii_lowercase();
                Ok(SearchKey::Header(name, self.text()?))
            }
            "BODY" => Ok(SearchKey::Body(self.text()?)),
            "TEXT" => Ok(SearchKey::Text(self.text()?)),
            "UID" => Ok(SearchKey::Uid(self.args.set()?)),
            "MODSEQ" => self.modseq(),
            "NOT" => Ok(SearchKey::Not(Box::new(self.key(depth + 1)?))),
            "OR" => {
                let left = self.key(depth + 1)?;
                let right = self.key(depth + 1)?;
                Ok(SearchKey::Or(Box::new(left), Box::new(right)))
            }
            _ => match SeqSet::parse(word, MOST_KEYS) {
                Some(set) => Ok(SearchKey::Seq(set)),
                None => bad("unknown search key"),
            },
        }
    }

    fn modseq(&mut self) -> Parsed<SearchKey> {
        if matches!(self.args.peek(), Some(Tok::Quoted(_))) {
            self.args.pos += 1;
            self.args.atom()?;
        }
        Ok(SearchKey::ModSeq(self.args.number()?))
    }
}

fn returns(args: &mut Args<'_>) -> Parsed<Vec<SearchReturn>> {
    args.open()?;
    let mut options = Vec::new();
    while !args.eat_close() {
        options.push(match args.atom()?.to_ascii_uppercase().as_str() {
            "MIN" => SearchReturn::Min,
            "MAX" => SearchReturn::Max,
            "ALL" => SearchReturn::All,
            "COUNT" => SearchReturn::Count,
            _ => return bad("unknown search return option"),
        });
    }
    if options.is_empty() {
        options.push(SearchReturn::All);
    }
    Ok(options)
}

pub fn parse_search(args: &mut Args<'_>, uid: bool) -> Parsed<Command> {
    let mut return_options = None;
    if matches!(args.peek(), Some(Tok::Atom(word)) if word.eq_ignore_ascii_case("RETURN")) {
        args.pos += 1;
        return_options = Some(returns(args)?);
    }
    let mut charset: Option<String> = None;
    if matches!(args.peek(), Some(Tok::Atom(word)) if word.eq_ignore_ascii_case("CHARSET")) {
        args.pos += 1;
        charset = Some(args.astring()?.to_ascii_uppercase());
    }
    let latin1 = match charset.as_deref() {
        None | Some("UTF-8" | "US-ASCII") => false,
        Some("ISO-8859-1") => true,
        Some(_) => {
            return Err(Reply::no_code(
                "BADCHARSET (UTF-8 US-ASCII ISO-8859-1)",
                "unsupported charset",
            ));
        }
    };
    let mut search = Search {
        args,
        charset_latin1: latin1,
        criteria: 0,
    };
    let mut keys = Vec::new();
    while !search.args.at_end() {
        keys.push(search.key(1)?);
    }
    if keys.is_empty() {
        return bad("a search key is expected");
    }
    let key = if keys.len() == 1 {
        keys.remove(0)
    } else {
        SearchKey::And(keys)
    };
    Ok(Command::Search {
        uid,
        returns: return_options,
        key,
    })
}
