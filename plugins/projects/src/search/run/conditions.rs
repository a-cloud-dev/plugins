macro_rules! listed {
    ($clause:literal, $slot:literal, $value:literal) => {
        concat!(
            " AND (",
            $clause,
            " -> 'in' -> '",
            $slot,
            "' IS NULL OR ",
            $value,
            " IN (SELECT jsonb_array_elements_text(",
            $clause,
            " -> 'in' -> '",
            $slot,
            "')))",
            " AND (",
            $clause,
            " -> 'out' -> '",
            $slot,
            "' IS NULL OR ",
            $value,
            " IS NULL OR ",
            $value,
            " NOT IN (SELECT jsonb_array_elements_text(",
            $clause,
            " -> 'out' -> '",
            $slot,
            "')))"
        )
    };
}

macro_rules! numbered {
    ($clause:literal, $slot:literal, $value:literal) => {
        concat!(
            " AND (",
            $clause,
            " -> 'in' -> '",
            $slot,
            "' IS NULL OR ",
            $value,
            " IN (SELECT cast(jsonb_array_elements_text(",
            $clause,
            " -> 'in' -> '",
            $slot,
            "') AS bigint)))",
            " AND (",
            $clause,
            " -> 'out' -> '",
            $slot,
            "' IS NULL OR ",
            $value,
            " IS NULL OR ",
            $value,
            " NOT IN (SELECT cast(jsonb_array_elements_text(",
            $clause,
            " -> 'out' -> '",
            $slot,
            "') AS bigint)))"
        )
    };
}

macro_rules! ranged {
    ($clause:literal, $slot:literal, $value:literal, $kind:literal) => {
        concat!(
            " AND (",
            $clause,
            " -> 'low' -> '",
            $slot,
            "' IS NULL OR ",
            $value,
            " >= cast(",
            $clause,
            " -> 'low' ->> '",
            $slot,
            "' AS ",
            $kind,
            "))",
            " AND (",
            $clause,
            " -> 'high' -> '",
            $slot,
            "' IS NULL OR ",
            $value,
            " <= cast(",
            $clause,
            " -> 'high' ->> '",
            $slot,
            "' AS ",
            $kind,
            "))"
        )
    };
}

macro_rules! related {
    ($clause:literal, $slot:literal, $table:literal, $column:literal, $kind:literal) => {
        concat!(
            " AND (",
            $clause,
            " -> 'in' -> '",
            $slot,
            "' IS NULL OR i.\"id\" IN (SELECT \"issue_id\" FROM \"",
            $table,
            "\" WHERE \"",
            $column,
            "\" IN (SELECT cast(jsonb_array_elements_text(",
            $clause,
            " -> 'in' -> '",
            $slot,
            "') AS ",
            $kind,
            "))))",
            " AND (",
            $clause,
            " -> 'out' -> '",
            $slot,
            "' IS NULL OR i.\"id\" NOT IN (SELECT \"issue_id\" FROM \"",
            $table,
            "\" WHERE \"",
            $column,
            "\" IN (SELECT cast(jsonb_array_elements_text(",
            $clause,
            " -> 'out' -> '",
            $slot,
            "') AS ",
            $kind,
            "))))",
            " AND (",
            $clause,
            " -> 'empty' -> '",
            $slot,
            "' IS NULL OR (i.\"id\" NOT IN (SELECT \"issue_id\" FROM \"",
            $table,
            "\")) = cast(",
            $clause,
            " -> 'empty' ->> '",
            $slot,
            "' AS boolean))"
        )
    };
}

macro_rules! absent {
    ($clause:literal, $slot:literal, $test:literal) => {
        concat!(
            " AND (",
            $clause,
            " -> 'empty' -> '",
            $slot,
            "' IS NULL OR (",
            $test,
            ") = cast(",
            $clause,
            " -> 'empty' ->> '",
            $slot,
            "' AS boolean))"
        )
    };
}

macro_rules! spelled {
    ($clause:literal, $slot:literal, $value:literal) => {
        concat!(
            " AND (",
            $clause,
            " -> 'like' -> '",
            $slot,
            "' IS NULL OR ",
            $value,
            " LIKE ALL (ARRAY(SELECT jsonb_array_elements_text(",
            $clause,
            " -> 'like' -> '",
            $slot,
            "'))))",
            " AND (",
            $clause,
            " -> 'unlike' -> '",
            $slot,
            "' IS NULL OR ",
            $value,
            " NOT LIKE ALL (ARRAY(SELECT jsonb_array_elements_text(",
            $clause,
            " -> 'unlike' -> '",
            $slot,
            "'))))"
        )
    };
}

macro_rules! anywhere {
    ($clause:literal, $slot:literal) => {
        concat!(
            " AND (", $clause, " -> 'text' -> ", $slot, " IS NULL OR (i.\"summary\" ILIKE ", $clause, " -> 'text' -> ", $slot,
            " ->> 1 OR i.\"description_text\" ILIKE ", $clause, " -> 'text' -> ", $slot,
            " ->> 1 OR coalesce(i.\"old_key\", '') ILIKE ", $clause, " -> 'text' -> ", $slot,
            " ->> 1 OR i.\"id\" IN (SELECT \"issue_id\" FROM \"comment\" WHERE \"audience\" IS NULL AND \"body_text\" ILIKE ", $clause, " -> 'text' -> ", $slot,
            " ->> 1)) = cast(", $clause, " -> 'text' -> ", $slot, " ->> 0 AS boolean))"
        )
    };
}
