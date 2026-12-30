use acloud::prelude::*;

pub struct Caller {
    pub id: String,
    pub name: String,
}

pub fn caller() -> Result<Caller> {
    let actor = me()?;
    if actor.is_service || actor.is_anonymous {
        return Err(Error::denied());
    }
    Ok(Caller {
        id: actor.id,
        name: actor.name,
    })
}

pub fn within(text: &str, bytes: usize) -> String {
    if text.len() <= bytes {
        return text.to_owned();
    }
    format!("{}…", text[..text.floor_char_boundary(bytes)].trim_end())
}

pub fn shortened(text: &str, most: usize) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= most {
        return line;
    }
    let cut: String = line.chars().take(most.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}
