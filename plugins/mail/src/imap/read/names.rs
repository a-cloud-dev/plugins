use super::super::command::Command;
use super::args::{Args, Parsed, bad};
use super::boxes::{append, id, list, select, status_items};
use super::lex::Tok;

fn names_command(name: &str, args: &mut Args<'_>) -> Parsed<Command> {
    match name {
        "LOGIN" => {
            let user = args.astring()?;
            let secret = args.astring()?;
            args.finish()?;
            Ok(Command::Login { user, secret })
        }
        "AUTHENTICATE" => {
            let mechanism = args.atom()?.to_ascii_uppercase();
            let initial = match args.next_tok() {
                Some(Tok::Atom(text)) => Some(text.clone()),
                Some(_) => return bad("invalid initial response"),
                None => None,
            };
            args.finish()?;
            Ok(Command::Authenticate { mechanism, initial })
        }
        "ENABLE" => {
            let mut names = Vec::new();
            while !args.at_end() {
                names.push(args.atom()?.to_ascii_uppercase());
                if names.len() > 16 {
                    return bad("too many extensions");
                }
            }
            if names.is_empty() {
                bad("an extension is expected")
            } else {
                Ok(Command::Enable(names))
            }
        }
        "ID" => id(args),
        _ => bad("unknown command"),
    }
}

pub fn boxes_or_names(name: &str, args: &mut Args<'_>) -> Parsed<Command> {
    match name {
        "SELECT" => select(args, false),
        "EXAMINE" => select(args, true),
        "CREATE" | "DELETE" | "SUBSCRIBE" | "UNSUBSCRIBE" => {
            let mailbox = args.mailbox()?;
            args.finish()?;
            Ok(match name {
                "CREATE" => Command::Create(mailbox),
                "DELETE" => Command::Delete(mailbox),
                "SUBSCRIBE" => Command::Subscribe(mailbox),
                _ => Command::Unsubscribe(mailbox),
            })
        }
        "RENAME" => {
            let from = args.mailbox()?;
            let to = args.mailbox()?;
            args.finish()?;
            Ok(Command::Rename(from, to))
        }
        "LIST" => list(args),
        "LSUB" => {
            let reference = args.astring()?;
            let pattern = args.mailbox()?;
            args.finish()?;
            Ok(Command::Lsub { reference, pattern })
        }
        "STATUS" => {
            let mailbox = args.mailbox()?;
            let items = status_items(args)?;
            args.finish()?;
            Ok(Command::Status { mailbox, items })
        }
        "APPEND" => append(args),
        _ => names_command(name, args),
    }
}
