use super::reply::Reply;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Hello { host: String, extended: bool },
    Mail { from: String, size: usize },
    To(String),
    Data,
    Chunk { size: usize, is_last: bool },
    SignIn { how: String, first: Option<String> },
    Secure,
    Reset,
    Nothing,
    Ask,
    Quit,
}

fn after<'a>(line: &'a str, start: &str) -> Option<&'a str> {
    let found = line.get(..start.len())?;
    let rest = &line[start.len()..];
    found.eq_ignore_ascii_case(start).then_some(rest)
}

fn path(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    let inside = text.strip_prefix('<')?;
    let mut quoted = false;
    let end = inside.char_indices().find(|(_, c)| {
        quoted ^= *c == '"';
        *c == '>' && !quoted
    });
    let (address, rest) = inside.split_at(end?.0);
    let address = match address.strip_prefix('@') {
        Some(route) => route.split_once(':')?.1,
        None => address,
    };
    let rest = &rest[1..];
    (rest.is_empty() || rest.starts_with(' ')).then_some((address, rest.trim()))
}

fn mail(rest: &str) -> Result<Command, Reply> {
    let (from, options) = path(rest).ok_or_else(Reply::syntax)?;
    let mut size = 0;
    for option in options.split_whitespace() {
        let (name, value) = option.split_once('=').unwrap_or((option, ""));
        match (name.to_ascii_uppercase().as_str(), value) {
            ("SIZE", value) => size = value.parse().map_err(|_| Reply::syntax())?,
            ("BODY", value)
                if ["7BIT", "8BITMIME"]
                    .iter()
                    .any(|one| value.eq_ignore_ascii_case(one)) => {}
            ("AUTH", _) => {}
            _ => return Err(Reply::new(555, "5.5.4 Parameter not supported")),
        }
    }
    Ok(Command::Mail {
        from: from.to_owned(),
        size,
    })
}

fn to(rest: &str) -> Result<Command, Reply> {
    let (address, options) = path(rest).ok_or_else(Reply::syntax)?;
    if !options.is_empty() {
        return Err(Reply::new(555, "5.5.4 Parameter not supported"));
    }
    Ok(Command::To(address.to_owned()))
}

fn chunk(rest: &str) -> Result<Command, Reply> {
    let mut words = rest.split_whitespace();
    let size = words.next().and_then(|size| size.parse().ok());
    let is_last = match words.next() {
        None => false,
        Some(word) if word.eq_ignore_ascii_case("LAST") => true,
        Some(_) => return Err(Reply::syntax()),
    };
    let size = size.filter(|_| words.next().is_none());
    let size = size.ok_or_else(Reply::syntax)?;
    Ok(Command::Chunk { size, is_last })
}

fn sign_in(rest: &str) -> Result<Command, Reply> {
    let mut words = rest.split_whitespace();
    let how = words.next().ok_or_else(Reply::syntax)?.to_ascii_uppercase();
    let first = words.next().map(str::to_owned);
    match words.next() {
        None => Ok(Command::SignIn { how, first }),
        Some(_) => Err(Reply::syntax()),
    }
}

fn hello(rest: &str, extended: bool) -> Result<Command, Reply> {
    let host = rest.trim();
    let is_usable =
        !host.is_empty() && host.len() <= 255 && host.bytes().all(|b| b.is_ascii_graphic());
    match is_usable {
        true => Ok(Command::Hello {
            host: host.to_owned(),
            extended,
        }),
        false => Err(Reply::syntax()),
    }
}

pub fn read(line: &[u8]) -> Result<Command, Reply> {
    let line = std::str::from_utf8(line).map_err(|_| Reply::syntax())?;
    let line = line.trim_end_matches("\r\n");
    if line.contains(|c: char| c.is_control()) {
        return Err(Reply::syntax());
    }
    if let Some(rest) = after(line, "MAIL FROM:") {
        return mail(rest);
    }
    if let Some(rest) = after(line, "RCPT TO:") {
        return to(rest);
    }
    let (name, rest) = line.split_once(' ').unwrap_or((line, ""));
    let alone = |command| match rest.trim() {
        "" => Ok(command),
        _ => Err(Reply::syntax()),
    };
    match name.trim_end().to_ascii_uppercase().as_str() {
        "EHLO" => hello(rest, true),
        "HELO" => hello(rest, false),
        "DATA" => alone(Command::Data),
        "BDAT" => chunk(rest),
        "AUTH" => sign_in(rest),
        "STARTTLS" => alone(Command::Secure),
        "RSET" => alone(Command::Reset),
        "QUIT" => alone(Command::Quit),
        "NOOP" => Ok(Command::Nothing),
        "VRFY" | "EXPN" => Ok(Command::Ask),
        "MAIL" | "RCPT" => Err(Reply::syntax()),
        _ => Err(Reply::new(500, "5.5.1 Command not recognized")),
    }
}
