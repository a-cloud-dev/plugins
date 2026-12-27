use acloud::prelude::*;

use crate::fail;

const DEEPEST: usize = 20;

struct Reader<'a> {
    rest: &'a str,
    depth: usize,
}

impl Reader<'_> {
    fn takes(&mut self, sign: char) -> bool {
        let Some(rest) = self.rest.trim_start().strip_prefix(sign) else {
            return false;
        };
        self.rest = rest;
        true
    }

    fn number(&mut self) -> Option<f64> {
        let text = self.rest.trim_start();
        let end = text
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(text.len());
        self.rest = &text[end..];
        text[..end].parse().ok()
    }

    fn one(&mut self) -> Option<f64> {
        if self.takes('-') {
            return self.number().map(|n| -n);
        }
        if !self.takes('(') {
            return self.number();
        }
        self.depth += 1;
        if self.depth > DEEPEST {
            return None;
        }
        let inner = self.sum()?;
        self.depth -= 1;
        self.takes(')').then_some(inner)
    }

    fn product(&mut self) -> Option<f64> {
        let mut total = self.one()?;
        loop {
            if self.takes('*') {
                total *= self.one()?;
            } else if self.takes('/') {
                total /= self.one()?;
            } else {
                return Some(total);
            }
        }
    }

    fn sum(&mut self) -> Option<f64> {
        let mut total = self.product()?;
        loop {
            if self.takes('+') {
                total += self.product()?;
            } else if self.takes('-') {
                total -= self.product()?;
            } else {
                return Some(total);
            }
        }
    }
}

pub fn result(text: &str) -> Result<String> {
    let mut reader = Reader {
        rest: text,
        depth: 0,
    };
    let total = reader
        .sum()
        .filter(|total| total.is_finite() && reader.rest.trim().is_empty());
    let total = total.ok_or_else(|| {
        fail::invalid(
            &format!("This cannot be calculated: {}", text.trim()),
            &format!("Das lässt sich nicht berechnen: {}", text.trim()),
        )
    })?;
    let rounded = (total * 100.0).round() / 100.0;
    Ok((rounded + 0.0).to_string())
}

#[cfg(test)]
mod tests {
    use super::result;

    #[test]
    fn numbers_are_calculated_in_the_usual_order() {
        for (text, wanted) in [
            ("1 + 2 * 3", "7"),
            (" (1 + 2) * 3 ", "9"),
            ("10 / 4 - 1", "1.5"),
            ("2 / 3", "0.67"),
            ("-2 + 2", "0"),
            ("0 * -3", "0"),
        ] {
            assert_eq!(result(text).unwrap(), wanted, "{text}");
        }
    }

    #[test]
    fn what_is_no_sum_is_refused() {
        let deep = "(".repeat(500);
        for text in [
            "",
            "1 +",
            "1 / 0",
            "two",
            "1 2",
            "1.2.3",
            "(1",
            deep.as_str(),
        ] {
            assert!(result(text).is_err(), "{text}");
        }
    }
}
