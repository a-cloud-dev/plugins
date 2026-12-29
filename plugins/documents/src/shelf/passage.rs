use acloud::db::statement;
use acloud::prelude::*;

use super::list::Hit;
use super::words::Words;
use crate::folded::Folded;

const BEFORE: usize = 24;
const AFTER: usize = 120;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passage {
    pub before: String,
    pub word: String,
    pub after: String,
    pub page: i64,
}

pub fn passages(hits: &[Hit], words: &Words) -> Result<Vec<(i64, Passage)>> {
    if hits.is_empty() || words.wanted.is_empty() {
        return Ok(Vec::new());
    }
    let papers: Vec<i64> = hits.iter().map(|hit| hit.paper).collect();
    let found: Vec<(i64, i64, String, String)> = statement(
        r#"SELECT f."paper", f."number", f."word",
                  substr(f."text", greatest(1, (f."at" * f."long") / f."short" - 400)::int, 1000)
           FROM (SELECT s."paper", s."number", w.word AS "word", s."text",
                        strpos(s."folded", w.word)::bigint AS "at",
                        length(s."text")::bigint AS "long",
                        greatest(1, length(s."folded"))::bigint AS "short",
                        row_number() OVER (PARTITION BY s."paper"
                            ORDER BY w.place, s."number") AS "rank"
                 FROM "sheet" s JOIN jsonb_array_elements_text($2)
                      WITH ORDINALITY AS w(word, place) ON strpos(s."folded", w.word) > 0
                 WHERE s."paper" IN (SELECT p.paper::bigint
                       FROM jsonb_array_elements_text($1) AS p(paper))) f
           WHERE f."rank" = 1"#,
    )
    .bind(Json(papers))
    .bind(Json(words.wanted.clone()))
    .rows()?;
    Ok(found
        .into_iter()
        .filter_map(|(paper, page, word, text)| Some((paper, cut(&text, &word, page)?)))
        .collect())
}

fn cut(text: &str, word: &str, page: i64) -> Option<Passage> {
    let folded = Folded::of(text);
    let at = folded.text.find(word)?;
    let start = folded.start(at);
    let word_start = |gap: usize| gap + text[gap..].chars().next().map_or(0, char::len_utf8);
    let start = text[..start]
        .rfind(char::is_whitespace)
        .map_or(0, word_start);
    let end = match folded.start(at + word.len()) {
        0 => text.len(),
        end => end,
    };
    let from = text.floor_char_boundary(start.saturating_sub(BEFORE));
    let to = text.ceil_char_boundary((end + AFTER).min(text.len()));
    let from = match text.get(from..start)?.find(char::is_whitespace) {
        Some(gap) if from > 0 => from + gap,
        _ => from,
    };
    Some(Passage {
        before: flat(text.get(from..start)?),
        word: flat(text.get(start..end)?),
        after: flat(text.get(end..to)?),
        page: page + 1,
    })
}

fn flat(text: &str) -> String {
    text.replace(['\n', '\t'], " ")
}

#[cfg(test)]
mod tests {
    use super::cut;

    #[test]
    fn a_passage_shows_the_words_as_they_were_written() {
        let text = "Sehr geehrte Frau Süßmilch,\nIhr Miet-\nvertrag beginnt am 1. Mai.";
        let found = cut(text, "mietvertrag", 2);
        let found =
            found.map(|passage| (passage.before, passage.word, passage.after, passage.page));
        let wanted = (
            "Sehr geehrte Frau Süßmilch, Ihr ".to_owned(),
            "Miet- vertrag".to_owned(),
            " beginnt am 1. Mai.".to_owned(),
            3,
        );
        assert_eq!(found, Some(wanted));
        assert_eq!(cut(text, "kaufvertrag", 0), None);
        assert_eq!(
            cut("Übersee", "ubersee", 0).map(|found| found.word),
            Some("Übersee".to_owned())
        );
    }
}
