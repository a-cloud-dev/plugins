use super::super::command::{Command, ListArgs, QResync, SelectParams, SeqSet, StatusItem};
use super::super::dates::parse_date_time;
use super::args::{Args, Parsed, bad};
use super::lex::Tok;

const MOST_KNOWN: usize = 1000;
const MOST_NAMED: usize = 30;
const LONGEST_NAMED: usize = 1024;

pub fn status_items(args: &mut Args<'_>) -> Parsed<Vec<StatusItem>> {
    args.open()?;
    let mut items = Vec::new();
    while !args.eat_close() {
        let name = args.atom()?.to_ascii_uppercase();
        items.push(match name.as_str() {
            "MESSAGES" => StatusItem::Messages,
            "RECENT" => StatusItem::Recent,
            "UIDNEXT" => StatusItem::UidNext,
            "UIDVALIDITY" => StatusItem::UidValidity,
            "UNSEEN" => StatusItem::Unseen,
            "DELETED" => StatusItem::Deleted,
            "SIZE" => StatusItem::Size,
            "HIGHESTMODSEQ" => StatusItem::HighestModSeq,
            "APPENDLIMIT" => StatusItem::AppendLimit,
            _ => return bad("unknown status item"),
        });
        if items.len() > 16 {
            return bad("too many status items");
        }
    }
    if items.is_empty() {
        return bad("at least one status item is required");
    }
    Ok(items)
}

pub fn select(args: &mut Args<'_>, read_only: bool) -> Parsed<Command> {
    let mailbox = args.mailbox()?;
    let mut params = SelectParams::default();
    if args.eat_open() {
        while !args.eat_close() {
            match args.atom()?.to_ascii_uppercase().as_str() {
                "CONDSTORE" => params.condstore = true,
                "QRESYNC" => params.qresync = Some(qresync(args)?),
                _ => return bad("unknown select parameter"),
            }
        }
    }
    args.finish()?;
    Ok(Command::Select {
        mailbox,
        params,
        read_only,
    })
}

fn qresync(args: &mut Args<'_>) -> Parsed<QResync> {
    args.open()?;
    let uidvalidity = u32::try_from(args.number()?).or_else(|_| bad("invalid uidvalidity"))?;
    let modseq = args.number()?;
    let mut known_uids = None;
    if matches!(args.peek(), Some(Tok::Atom(_))) {
        let text = args.atom()?;
        known_uids =
            Some(SeqSet::parse(text, MOST_KNOWN).map_or_else(|| bad("invalid known uids"), Ok)?);
    }
    if args.eat_open() {
        let mut depth = 1_u32;
        while depth > 0 {
            match args.next_tok() {
                Some(Tok::Open) => depth += 1,
                Some(Tok::Close) => depth -= 1,
                Some(_) if depth < 3 => {}
                _ => return bad("invalid sequence match data"),
            }
        }
    }
    if !args.eat_close() {
        return bad(") is expected");
    }
    Ok(QResync {
        uidvalidity,
        modseq,
        known_uids,
    })
}

pub fn list(args: &mut Args<'_>) -> Parsed<Command> {
    let mut list = ListArgs::default();
    if args.eat_open() {
        list.extended = true;
        while !args.eat_close() {
            match args.atom()?.to_ascii_uppercase().as_str() {
                "SUBSCRIBED" => list.subscribed_only = true,
                "SPECIAL-USE" => list.special_use_only = true,
                "RECURSIVEMATCH" | "REMOTE" => {}
                _ => return bad("unknown selection option"),
            }
        }
    }
    list.reference = args.astring()?;
    if args.eat_open() {
        list.extended = true;
        while !args.eat_close() {
            list.patterns.push(args.mailbox()?);
            if list.patterns.len() > 16 {
                return bad("too many patterns");
            }
        }
    } else {
        list.patterns.push(args.mailbox()?);
    }
    if matches!(args.peek(), Some(Tok::Atom(word)) if word.eq_ignore_ascii_case("RETURN")) {
        args.pos += 1;
        list.extended = true;
        args.open()?;
        while !args.eat_close() {
            match args.atom()?.to_ascii_uppercase().as_str() {
                "SUBSCRIBED" => list.return_subscribed = true,
                "CHILDREN" => list.return_children = true,
                "SPECIAL-USE" => list.return_special_use = true,
                "STATUS" => list.return_status = Some(status_items(args)?),
                _ => return bad("unknown return option"),
            }
        }
    }
    args.finish()?;
    Ok(Command::List(list))
}

pub fn id(args: &mut Args<'_>) -> Parsed<Command> {
    if matches!(args.peek(), Some(Tok::Atom(word)) if word.eq_ignore_ascii_case("NIL")) {
        args.pos += 1;
        args.finish()?;
        return Ok(Command::Id(None));
    }
    args.open()?;
    let mut pairs = Vec::new();
    while !args.eat_close() {
        if pairs.len() >= MOST_NAMED {
            return bad("too many ID parameters");
        }
        let field = args.astring()?;
        let value = if matches!(args.peek(), Some(Tok::Atom(word)) if word.eq_ignore_ascii_case("NIL"))
        {
            args.pos += 1;
            None
        } else {
            Some(args.astring()?)
        };
        if field.len() > LONGEST_NAMED || value.as_ref().is_some_and(|v| v.len() > LONGEST_NAMED) {
            return bad("ID parameter too long");
        }
        pairs.push((field, value));
    }
    args.finish()?;
    Ok(Command::Id(Some(pairs)))
}

pub fn append(args: &mut Args<'_>) -> Parsed<Command> {
    let mailbox = args.mailbox()?;
    let flags = match args.peek() {
        Some(Tok::Open) => args.flags(true)?,
        _ => Vec::new(),
    };
    let date = match args.peek() {
        Some(Tok::Quoted(text)) => {
            args.pos += 1;
            Some(parse_date_time(text).map_or_else(|| bad("invalid date-time"), Ok)?)
        }
        _ => None,
    };
    let Some(Tok::Upload) = args.next_tok() else {
        return bad("a message literal is expected");
    };
    args.finish()?;
    Ok(Command::Append {
        mailbox,
        flags,
        date,
    })
}
