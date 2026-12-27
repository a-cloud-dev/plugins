use std::fmt;

use acloud::db::statement;
use acloud::prelude::*;

const KEEP: &str = "90 days";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Place {
    pub turn: i64,
    since: i64,
}

impl Place {
    pub(super) fn first(turn: i64) -> Self {
        Self {
            turn: 0,
            since: turn,
        }
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        let (turn, since) = text.split_once('.').unwrap_or((text, "0"));
        let place = Self {
            turn: turn.parse().ok()?,
            since: since.parse().ok()?,
        };
        (place.turn >= 0 && place.since >= 0).then_some(place)
    }

    pub(super) fn is_known(self, turn: i64, floor: i64) -> bool {
        let reached = self.gone_after();
        reached <= turn && reached >= floor
    }

    pub(super) fn at(self, turn: i64) -> Self {
        Self { turn, ..self }
    }

    pub(super) fn gone_after(self) -> i64 {
        self.turn.max(self.since)
    }
}

impl fmt::Display for Place {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.turn < self.since {
            write!(out, "{}.{}", self.turn, self.since)
        } else {
            write!(out, "{}", self.turn)
        }
    }
}

pub fn forget_old() -> Result<()> {
    let old: Vec<(Id, i64)> = statement(
        "SELECT book, max(turn) FROM gone WHERE at < now() - cast($1 AS interval) GROUP BY book",
    )
    .bind(KEEP.to_owned())
    .rows()?;
    for (book, turn) in old {
        statement("UPDATE address_book SET floor = greatest(floor, $2) WHERE id = $1")
            .bind(book)
            .bind(turn)
            .execute()?;
        statement("DELETE FROM gone WHERE book = $1 AND turn <= $2")
            .bind(book)
            .bind(turn)
            .execute()?;
        acloud::db::save()?;
    }
    statement(
        "DELETE FROM hidden h WHERE NOT EXISTS (SELECT 1 FROM card c WHERE c.id = h.card)
           AND NOT EXISTS (SELECT 1 FROM gone g WHERE g.card = h.card)",
    )
    .execute()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Place;

    #[test]
    fn a_first_round_that_takes_long_stays_valid_when_old_traces_go() {
        let place = Place::first(40).at(7);
        assert_eq!(place.to_string(), "7.40");
        assert_eq!(Place::parse("7.40"), Some(place));
        assert!(place.is_known(50, 40));
        assert!(!place.is_known(50, 41));
        assert_eq!(place.at(40).to_string(), "40");
    }

    #[test]
    fn a_place_from_nowhere_is_not_known() {
        for text in ["", "x", "-1", "1.-2", "1.2.3"] {
            assert_eq!(Place::parse(text), None, "{text}");
        }
        let known = |text: &str| Place::parse(text).is_some_and(|place| place.is_known(9, 5));
        assert!(known("5") && known("9"));
        assert!(!known("4") && !known("10") && !known("3.10"));
    }
}
