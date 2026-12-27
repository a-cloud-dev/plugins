macro_rules! below {
    () => {
        "below AS (
             SELECT id FROM wiki_page WHERE parent = $5
             UNION ALL SELECT p.id FROM wiki_page p JOIN below ON p.parent = below.id)"
    };
}

macro_rules! on_page {
    () => {
        "p.state = 'current' AND p.published IS NOT NULL
         AND ($5::bigint IS NULL OR p.id IN (SELECT id FROM below))
         AND p.space = ANY(ARRAY(SELECT id FROM space WHERE archived_at IS NULL AND ($6::text IS NULL OR key = $6)))
         AND ($7::jsonb IS NULL OR EXISTS (
             SELECT 1 FROM page_label l WHERE l.page = p.id AND l.label = ANY(ARRAY(SELECT jsonb_array_elements_text($7::jsonb)))))
         AND "
    };
}

macro_rules! wanted {
    () => {
        concat!(
            on_page!(),
            "($8::jsonb IS NULL OR p.editor = ANY(ARRAY(SELECT jsonb_array_elements_text($8::jsonb))))
             AND ($9::timestamptz IS NULL OR p.edited_at >= $9)
             AND ($10::bool IS NULL OR p.is_post = $10) AND "
        )
    };
}

macro_rules! given {
    ($asked:literal, $name:literal) => {
        concat!(
            "(ARRAY(SELECT jsonb_array_elements_text(",
            $asked,
            "::jsonb -> '",
            $name,
            "')))"
        )
    };
}

macro_rules! holds {
    ($asked:literal, $text:literal) => {
        concat!(
            "(NOT (",
            $asked,
            "::jsonb ->> 'strict')::bool OR EXISTS (
                 SELECT 1 FROM (
                     SELECT body, lower(body COLLATE \"C\") AS simple FROM (SELECT ",
            $text,
            " AS body OFFSET 0) plain OFFSET 0) whole
                 WHERE whole.simple LIKE ALL ",
            given!($asked, "like"),
            " AND lower(whole.body) ~ ALL ",
            given!($asked, "exact"),
            " AND NOT (whole.simple LIKE ANY ",
            given!($asked, "unlike"),
            " AND lower(whole.body) ~ ANY ",
            given!($asked, "never"),
            ")))"
        )
    };
}

macro_rules! terms {
    ($asked:literal) => {
        concat!(
            "term AS MATERIALIZED (
                 SELECT (value ->> 'clause')::int AS clause, value ->> 'word' AS value, left(value ->> 'word', 1) AS first
                 FROM jsonb_array_elements(", $asked, "::jsonb -> 'terms') LIMIT 6)"
        )
    };
}

macro_rules! look {
    ($asked:literal, $text:literal) => {
        concat!(
            " LEFT JOIN LATERAL (
                 SELECT strpos(lower(",
            $text,
            "), value) AS at
                 FROM jsonb_array_elements_text(",
            $asked,
            "::jsonb -> 'looks') WITH ORDINALITY AS wanted(value, place)
                 WHERE strpos(lower(",
            $text,
            "), value) > 0 ORDER BY place LIMIT 1) look ON TRUE "
        )
    };
}

macro_rules! excerpt {
    ($text:literal) => {
        concat!(
            "CASE WHEN look.at > 61 THEN '…' ELSE '' END || substr(",
            $text,
            ", greatest(coalesce(look.at, 1) - 60, 1), 220)"
        )
    };
}
