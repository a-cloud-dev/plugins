use super::super::command::{Command, FetchItem, Section, SectionSpec, StoreMode};
use super::args::{Args, Parsed, bad};
use super::lex::Tok;

const MOST_ITEMS: usize = 64;
const MOST_NAMES: usize = 64;
const MAX_PATH_DEPTH: usize = 32;

fn parse_path(text: &str) -> Parsed<(Vec<u32>, &str)> {
    let mut path = Vec::new();
    let mut rest = text;
    loop {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 {
            break;
        }
        if path.len() >= MAX_PATH_DEPTH || digits > 9 {
            return bad("section too deep");
        }
        let value: u32 = rest[..digits]
            .parse()
            .or_else(|_| bad("invalid part number"))?;
        if value == 0 {
            return bad("invalid part number");
        }
        path.push(value);
        rest = &rest[digits..];
        match rest.strip_prefix('.') {
            Some(after) => rest = after,
            None => break,
        }
    }
    Ok((path, rest))
}

fn parse_names(text: &str, max: usize) -> Parsed<Vec<String>> {
    let inner = text
        .trim()
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
        .map_or_else(|| bad("header field list expected"), Ok)?;
    let mut names = Vec::new();
    for word in inner.split_ascii_whitespace() {
        if names.len() >= max {
            return bad("too many header names");
        }
        names.push(word.trim_matches('"').to_owned());
    }
    if names.is_empty() {
        bad("header field list is empty")
    } else {
        Ok(names)
    }
}

pub fn parse_section(inner: &str, max_names: usize) -> Parsed<Section> {
    let (path, rest) = parse_path(inner)?;
    let upper = rest.to_ascii_uppercase();
    let spec = if upper.is_empty() {
        None
    } else if upper == "HEADER" {
        Some(SectionSpec::Header)
    } else if upper == "TEXT" {
        Some(SectionSpec::Text)
    } else if upper == "MIME" {
        Some(SectionSpec::Mime)
    } else if let Some(names) = upper.strip_prefix("HEADER.FIELDS.NOT") {
        Some(SectionSpec::HeaderFields {
            names: parse_names(&rest[rest.len() - names.len()..], max_names)?,
            exclude: true,
        })
    } else if let Some(names) = upper.strip_prefix("HEADER.FIELDS") {
        Some(SectionSpec::HeaderFields {
            names: parse_names(&rest[rest.len() - names.len()..], max_names)?,
            exclude: false,
        })
    } else {
        return bad("unknown section");
    };
    if matches!(spec, Some(SectionSpec::Mime)) && path.is_empty() {
        return bad("MIME needs a part number");
    }
    Ok(Section { path, spec })
}

fn parse_partial(text: &str) -> Parsed<Option<(u64, u64)>> {
    if text.is_empty() {
        return Ok(None);
    }
    let inner = text
        .strip_prefix('<')
        .and_then(|rest| rest.strip_suffix('>'))
        .map_or_else(|| bad("invalid partial"), Ok)?;
    let (start, length) = inner
        .split_once('.')
        .map_or_else(|| bad("invalid partial"), Ok)?;
    let start: u64 = start.parse().or_else(|_| bad("invalid partial"))?;
    let length: u64 = length.parse().or_else(|_| bad("invalid partial"))?;
    if length == 0 {
        bad("invalid partial length")
    } else {
        Ok(Some((start, length)))
    }
}

fn bracket_split(text: &str) -> Option<(&str, &str, &str)> {
    let open = text.find('[')?;
    let close = text.rfind(']')?;
    (close > open).then(|| (&text[..open], &text[open + 1..close], &text[close + 1..]))
}

fn macro_items(upper: &str) -> Option<Vec<FetchItem>> {
    let mut items = vec![FetchItem::Flags, FetchItem::InternalDate, FetchItem::Size];
    match upper {
        "FAST" => {}
        "ALL" => items.push(FetchItem::Envelope),
        "FULL" => {
            items.push(FetchItem::Envelope);
            items.push(FetchItem::BodyStructure { extended: false });
        }
        _ => return None,
    }
    Some(items)
}

fn simple_item(upper: &str) -> Option<FetchItem> {
    let legacy = |name: &'static str, spec: Option<SectionSpec>, peek: bool| FetchItem::Section {
        section: Section {
            path: Vec::new(),
            spec,
        },
        peek,
        partial: None,
        legacy: Some(name),
    };
    Some(match upper {
        "FLAGS" => FetchItem::Flags,
        "UID" => FetchItem::Uid,
        "INTERNALDATE" => FetchItem::InternalDate,
        "RFC822.SIZE" => FetchItem::Size,
        "ENVELOPE" => FetchItem::Envelope,
        "BODYSTRUCTURE" => FetchItem::BodyStructure { extended: true },
        "BODY" => FetchItem::BodyStructure { extended: false },
        "MODSEQ" => FetchItem::ModSeq,
        "RFC822" => legacy("RFC822", None, false),
        "RFC822.HEADER" => legacy("RFC822.HEADER", Some(SectionSpec::Header), true),
        "RFC822.TEXT" => legacy("RFC822.TEXT", Some(SectionSpec::Text), false),
        _ => return None,
    })
}

fn bracket_item(text: &str, max_names: usize) -> Parsed<FetchItem> {
    let Some((name, inner, tail)) = bracket_split(text) else {
        return bad("unknown fetch item");
    };
    match name.to_ascii_uppercase().as_str() {
        "BODY" | "BODY.PEEK" => {
            let peek = name.eq_ignore_ascii_case("BODY.PEEK");
            Ok(FetchItem::Section {
                section: parse_section(inner, max_names)?,
                peek,
                partial: parse_partial(tail)?,
                legacy: None,
            })
        }
        _ => bad("unknown fetch item"),
    }
}

fn item(text: &str, max_names: usize) -> Parsed<Vec<FetchItem>> {
    let upper = text.to_ascii_uppercase();
    if let Some(items) = macro_items(&upper) {
        return Ok(items);
    }
    if let Some(simple) = simple_item(&upper) {
        return Ok(vec![simple]);
    }
    Ok(vec![bracket_item(text, max_names)?])
}

pub fn parse_fetch(args: &mut Args<'_>, uid: bool) -> Parsed<Command> {
    let set = args.set()?;
    let max_items = MOST_ITEMS;
    let max_names = MOST_NAMES;
    let mut items = Vec::new();
    if args.eat_open() {
        while !args.eat_close() {
            items.extend(item(args.atom()?, max_names)?);
            if items.len() > max_items {
                return bad("too many fetch items");
            }
        }
    } else {
        items.extend(item(args.atom()?, max_names)?);
    }
    if items.is_empty() {
        return bad("fetch items are expected");
    }
    let mut changed_since = None;
    let mut vanished = false;
    if args.eat_open() {
        while !args.eat_close() {
            match args.atom()?.to_ascii_uppercase().as_str() {
                "CHANGEDSINCE" => changed_since = Some(args.number()?),
                "VANISHED" => vanished = true,
                _ => return bad("unknown fetch modifier"),
            }
        }
    }
    args.finish()?;
    if vanished && (!uid || changed_since.is_none()) {
        return bad("VANISHED needs UID FETCH with CHANGEDSINCE");
    }
    if uid && !items.contains(&FetchItem::Uid) {
        items.insert(0, FetchItem::Uid);
    }
    if changed_since.is_some() && !items.contains(&FetchItem::ModSeq) {
        items.push(FetchItem::ModSeq);
    }
    Ok(Command::Fetch {
        uid,
        set,
        items,
        changed_since,
        vanished,
    })
}

pub fn parse_store(args: &mut Args<'_>, uid: bool) -> Parsed<Command> {
    let set = args.set()?;
    let mut unchanged_since = None;
    if args.eat_open() {
        while !args.eat_close() {
            match args.atom()?.to_ascii_uppercase().as_str() {
                "UNCHANGEDSINCE" => unchanged_since = Some(args.number()?),
                _ => return bad("unknown store modifier"),
            }
        }
    }
    let name = args.atom()?.to_ascii_uppercase();
    let (mode, rest) = if let Some(rest) = name.strip_prefix('+') {
        (StoreMode::Add, rest)
    } else if let Some(rest) = name.strip_prefix('-') {
        (StoreMode::Remove, rest)
    } else {
        (StoreMode::Replace, name.as_str())
    };
    let silent = match rest {
        "FLAGS" => false,
        "FLAGS.SILENT" => true,
        _ => return bad("unknown store item"),
    };
    let parenthesised = matches!(args.peek(), Some(Tok::Open));
    let flags = args.flags(parenthesised)?;
    if !parenthesised && flags.is_empty() {
        return bad("flags are expected");
    }
    args.finish()?;
    Ok(Command::Store {
        uid,
        set,
        mode,
        silent,
        flags,
        unchanged_since,
    })
}
