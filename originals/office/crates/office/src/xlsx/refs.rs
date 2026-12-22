pub fn column_number(letters: &str) -> Option<u32> {
    if letters.is_empty() || letters.len() > 3 {
        return None;
    }
    let mut value = 0u32;
    for character in letters.chars() {
        if !character.is_ascii_alphabetic() {
            return None;
        }
        value = value * 26 + (character.to_ascii_uppercase() as u32 - 'A' as u32 + 1);
    }
    (value <= 16384).then_some(value)
}

pub fn column_letters(mut number: u32) -> String {
    let mut out = Vec::new();
    while number > 0 {
        number -= 1;
        out.push(b'A' + (number % 26) as u8);
        number /= 26;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

pub fn parse_cell(reference: &str) -> Option<(u32, u32)> {
    let split = reference.find(|c: char| c.is_ascii_digit())?;
    let column = column_number(&reference[..split])?;
    let row: u32 = reference[split..].parse().ok()?;
    (1..=1_048_576).contains(&row).then_some((row, column))
}

pub fn parse_range(reference: &str) -> Option<((u32, u32), (u32, u32))> {
    match reference.split_once(':') {
        Some((a, b)) => Some((parse_cell(a)?, parse_cell(b)?)),
        None => {
            let cell = parse_cell(reference)?;
            Some((cell, cell))
        }
    }
}

pub fn row_id(position: u32) -> String {
    format!("r{position}")
}

pub fn col_id(position: u32) -> String {
    format!("c{position}")
}

pub fn shift_formula(formula: &str, rows: i64, columns: i64) -> String {
    let characters: Vec<char> = formula.chars().collect();
    let mut out = String::with_capacity(formula.len());
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        if character == '"' || character == '\'' {
            let end = quoted_end(&characters, index);
            out.extend(&characters[index..end]);
            index = end;
            continue;
        }
        if character.is_ascii_alphabetic() || character == '$' {
            let start = index;
            let word_end = reference_end(&characters, start);
            let word: String = characters[start..word_end].iter().collect();
            let previous = start.checked_sub(1).map(|i| characters[i]);
            let next = characters.get(word_end).copied();
            let joined =
                previous.is_some_and(|p| p.is_ascii_alphanumeric() || p == '_' || p == '.');
            let function = next == Some('(');
            match (joined, function, shift_reference(&word, rows, columns)) {
                (false, false, Some(shifted)) => out.push_str(&shifted),
                _ => out.push_str(&word),
            }
            index = word_end;
            continue;
        }
        out.push(character);
        index += 1;
    }
    out
}

fn quoted_end(characters: &[char], start: usize) -> usize {
    let quote = characters[start];
    let mut index = start + 1;
    while index < characters.len() {
        if characters[index] == quote {
            if characters.get(index + 1) == Some(&quote) {
                index += 2;
                continue;
            }
            return index + 1;
        }
        index += 1;
    }
    characters.len()
}

fn reference_end(characters: &[char], start: usize) -> usize {
    let mut index = start;
    while index < characters.len()
        && (characters[index].is_ascii_alphanumeric()
            || characters[index] == '$'
            || characters[index] == '_')
    {
        index += 1;
    }
    index
}

fn shift_reference(word: &str, rows: i64, columns: i64) -> Option<String> {
    let (column_absolute, rest) = match word.strip_prefix('$') {
        Some(rest) => (true, rest),
        None => (false, word),
    };
    let split = rest.find(|c: char| c == '$' || c.is_ascii_digit())?;
    let letters = &rest[..split];
    let after = &rest[split..];
    let (row_absolute, digits) = match after.strip_prefix('$') {
        Some(digits) => (true, digits),
        None => (false, after),
    };
    let column = column_number(letters)?;
    let row: i64 = digits.parse().ok()?;
    let new_column = if column_absolute {
        i64::from(column)
    } else {
        i64::from(column) + columns
    };
    let new_row = if row_absolute { row } else { row + rows };
    if !(1..=16384).contains(&new_column) || !(1..=1_048_576).contains(&new_row) {
        return None;
    }
    Some(format!(
        "{}{}{}{}",
        if column_absolute { "$" } else { "" },
        column_letters(new_column as u32),
        if row_absolute { "$" } else { "" },
        new_row
    ))
}
