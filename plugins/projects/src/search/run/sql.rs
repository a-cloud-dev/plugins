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
            " AND (", $clause, " -> 'text' -> ", $slot, " IS NULL OR (lower(i.\"summary\") LIKE ", $clause, " -> 'text' -> ", $slot,
            " ->> 1 OR lower(i.\"description_text\") LIKE ", $clause, " -> 'text' -> ", $slot,
            " ->> 1 OR i.\"id\" IN (SELECT \"issue_id\" FROM \"comment\" WHERE lower(\"body_text\") LIKE ", $clause, " -> 'text' -> ", $slot,
            " ->> 1)) = cast(", $clause, " -> 'text' -> ", $slot, " ->> 0 AS boolean))"
        )
    };
}

macro_rules! matching {
    ($clause:literal) => {
        concat!(
            "(", $clause, " IS NOT NULL",
            numbered!($clause, "id", "i.\"id\""),
            numbered!($clause, "project", "i.\"project_id\""),
            numbered!($clause, "type", "i.\"type_id\""),
            numbered!($clause, "status", "i.\"status_id\""),
            numbered!($clause, "sprint", "i.\"sprint_id\""),
            numbered!($clause, "parent", "i.\"parent_id\""),
            numbered!($clause, "priority", "i.\"priority\""),
            listed!($clause, "assignee", "i.\"assignee_id\""),
            listed!($clause, "reporter", "i.\"reporter_id\""),
            listed!($clause, "resolution", "lower(i.\"resolution\")"),
            ranged!($clause, "points", "i.\"points\"", "double precision"),
            ranged!($clause, "created", "i.\"created_at\"", "bigint"),
            ranged!($clause, "updated", "i.\"updated_at\"", "bigint"),
            ranged!($clause, "resolved", "i.\"resolved_at\"", "bigint"),
            ranged!($clause, "due", "i.\"due_date\" COLLATE \"C\"", "text"),
            ranged!($clause, "start", "i.\"start_date\" COLLATE \"C\"", "text"),
            related!($clause, "component", "issue_component", "component_id", "bigint"),
            related!($clause, "fixversion", "issue_version", "version_id", "bigint"),
            related!($clause, "watcher", "watcher", "user_id", "text"),
            " AND (", $clause, " -> 'in' -> 'label' IS NULL OR cast(lower(cast(i.\"labels\" AS text)) AS jsonb) ?| ARRAY(SELECT jsonb_array_elements_text(", $clause, " -> 'in' -> 'label')))",
            " AND (", $clause, " -> 'out' -> 'label' IS NULL OR NOT cast(lower(cast(i.\"labels\" AS text)) AS jsonb) ?| ARRAY(SELECT jsonb_array_elements_text(", $clause, " -> 'out' -> 'label')))",
            absent!($clause, "sprint", "i.\"sprint_id\" IS NULL"),
            absent!($clause, "parent", "i.\"parent_id\" IS NULL"),
            absent!($clause, "assignee", "i.\"assignee_id\" IS NULL"),
            absent!($clause, "reporter", "i.\"reporter_id\" IS NULL"),
            absent!($clause, "resolution", "i.\"resolution\" IS NULL"),
            absent!($clause, "points", "i.\"points\" IS NULL"),
            absent!($clause, "resolved", "i.\"resolved_at\" IS NULL"),
            absent!($clause, "due", "i.\"due_date\" IS NULL"),
            absent!($clause, "start", "i.\"start_date\" IS NULL"),
            absent!($clause, "label", "i.\"labels\" = '[]'"),
            absent!($clause, "description", "i.\"description_text\" = ''"),
            spelled!($clause, "summary", "lower(i.\"summary\")"),
            spelled!($clause, "description", "lower(i.\"description_text\")"),
            anywhere!($clause, "0"),
            anywhere!($clause, "1"),
            anywhere!($clause, "2"),
            ")"
        )
    };
}

macro_rules! scope {
    () => {
        " WHERE i.\"project_id\" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint)) AND "
    };
}

pub const COUNT: &str = concat!(
    "SELECT count(*) FROM \"issue\" i",
    scope!(),
    matching!("$2")
);

pub const IDS: &str = concat!(
    "SELECT coalesce(jsonb_agg(i.\"id\"), '[]') FROM \"issue\" i",
    scope!(),
    matching!("$2")
);

pub const PAGE: &str = concat!(
    r#"SELECT i."id", count(*) OVER () FROM "issue" i
  JOIN "project" p ON p."id" = i."project_id"
  JOIN "issue_type" ty ON ty."id" = i."type_id"
  JOIN "status" st ON st."id" = i."status_id""#,
    scope!(),
    matching!("$2"),
    r#"
  ORDER BY (CASE WHEN $3 -> 0 ->> 1 = 'asc' THEN CASE $3 -> 0 ->> 0
      WHEN 'priority' THEN cast(i."priority" AS double precision)
      WHEN 'created' THEN cast(i."created_at" AS double precision)
      WHEN 'updated' THEN cast(i."updated_at" AS double precision)
      WHEN 'resolved' THEN cast(i."resolved_at" AS double precision)
      WHEN 'points' THEN i."points"
      WHEN 'status' THEN cast(st."position" AS double precision)
      WHEN 'type' THEN cast(ty."position" AS double precision)
      WHEN 'assignee' THEN cast($4 ->> i."assignee_id" AS double precision)
    END END) ASC NULLS LAST,
    (CASE WHEN $3 -> 0 ->> 1 = 'desc' THEN CASE $3 -> 0 ->> 0
      WHEN 'priority' THEN cast(i."priority" AS double precision)
      WHEN 'created' THEN cast(i."created_at" AS double precision)
      WHEN 'updated' THEN cast(i."updated_at" AS double precision)
      WHEN 'resolved' THEN cast(i."resolved_at" AS double precision)
      WHEN 'points' THEN i."points"
      WHEN 'status' THEN cast(st."position" AS double precision)
      WHEN 'type' THEN cast(ty."position" AS double precision)
      WHEN 'assignee' THEN cast($4 ->> i."assignee_id" AS double precision)
    END END) DESC NULLS LAST,
    (CASE WHEN $3 -> 0 ->> 1 = 'asc' THEN CASE $3 -> 0 ->> 0
      WHEN 'due' THEN i."due_date"
      WHEN 'start' THEN i."start_date"
      WHEN 'summary' THEN lower(i."summary")
      WHEN 'rank' THEN i."rank"
      WHEN 'key' THEN concat(p."key", '-', to_char(i."number", 'FM0000000000'))
    END END) COLLATE "C" ASC NULLS LAST,
    (CASE WHEN $3 -> 0 ->> 1 = 'desc' THEN CASE $3 -> 0 ->> 0
      WHEN 'due' THEN i."due_date"
      WHEN 'start' THEN i."start_date"
      WHEN 'summary' THEN lower(i."summary")
      WHEN 'rank' THEN i."rank"
      WHEN 'key' THEN concat(p."key", '-', to_char(i."number", 'FM0000000000'))
    END END) COLLATE "C" DESC NULLS LAST,
    (CASE WHEN $3 -> 1 ->> 1 = 'asc' THEN CASE $3 -> 1 ->> 0
      WHEN 'priority' THEN cast(i."priority" AS double precision)
      WHEN 'created' THEN cast(i."created_at" AS double precision)
      WHEN 'updated' THEN cast(i."updated_at" AS double precision)
      WHEN 'resolved' THEN cast(i."resolved_at" AS double precision)
      WHEN 'points' THEN i."points"
      WHEN 'status' THEN cast(st."position" AS double precision)
      WHEN 'type' THEN cast(ty."position" AS double precision)
      WHEN 'assignee' THEN cast($4 ->> i."assignee_id" AS double precision)
    END END) ASC NULLS LAST,
    (CASE WHEN $3 -> 1 ->> 1 = 'desc' THEN CASE $3 -> 1 ->> 0
      WHEN 'priority' THEN cast(i."priority" AS double precision)
      WHEN 'created' THEN cast(i."created_at" AS double precision)
      WHEN 'updated' THEN cast(i."updated_at" AS double precision)
      WHEN 'resolved' THEN cast(i."resolved_at" AS double precision)
      WHEN 'points' THEN i."points"
      WHEN 'status' THEN cast(st."position" AS double precision)
      WHEN 'type' THEN cast(ty."position" AS double precision)
      WHEN 'assignee' THEN cast($4 ->> i."assignee_id" AS double precision)
    END END) DESC NULLS LAST,
    (CASE WHEN $3 -> 1 ->> 1 = 'asc' THEN CASE $3 -> 1 ->> 0
      WHEN 'due' THEN i."due_date"
      WHEN 'start' THEN i."start_date"
      WHEN 'summary' THEN lower(i."summary")
      WHEN 'rank' THEN i."rank"
      WHEN 'key' THEN concat(p."key", '-', to_char(i."number", 'FM0000000000'))
    END END) COLLATE "C" ASC NULLS LAST,
    (CASE WHEN $3 -> 1 ->> 1 = 'desc' THEN CASE $3 -> 1 ->> 0
      WHEN 'due' THEN i."due_date"
      WHEN 'start' THEN i."start_date"
      WHEN 'summary' THEN lower(i."summary")
      WHEN 'rank' THEN i."rank"
      WHEN 'key' THEN concat(p."key", '-', to_char(i."number", 'FM0000000000'))
    END END) COLLATE "C" DESC NULLS LAST,
    (CASE WHEN $3 -> 2 ->> 1 = 'asc' THEN CASE $3 -> 2 ->> 0
      WHEN 'priority' THEN cast(i."priority" AS double precision)
      WHEN 'created' THEN cast(i."created_at" AS double precision)
      WHEN 'updated' THEN cast(i."updated_at" AS double precision)
      WHEN 'resolved' THEN cast(i."resolved_at" AS double precision)
      WHEN 'points' THEN i."points"
      WHEN 'status' THEN cast(st."position" AS double precision)
      WHEN 'type' THEN cast(ty."position" AS double precision)
      WHEN 'assignee' THEN cast($4 ->> i."assignee_id" AS double precision)
    END END) ASC NULLS LAST,
    (CASE WHEN $3 -> 2 ->> 1 = 'desc' THEN CASE $3 -> 2 ->> 0
      WHEN 'priority' THEN cast(i."priority" AS double precision)
      WHEN 'created' THEN cast(i."created_at" AS double precision)
      WHEN 'updated' THEN cast(i."updated_at" AS double precision)
      WHEN 'resolved' THEN cast(i."resolved_at" AS double precision)
      WHEN 'points' THEN i."points"
      WHEN 'status' THEN cast(st."position" AS double precision)
      WHEN 'type' THEN cast(ty."position" AS double precision)
      WHEN 'assignee' THEN cast($4 ->> i."assignee_id" AS double precision)
    END END) DESC NULLS LAST,
    (CASE WHEN $3 -> 2 ->> 1 = 'asc' THEN CASE $3 -> 2 ->> 0
      WHEN 'due' THEN i."due_date"
      WHEN 'start' THEN i."start_date"
      WHEN 'summary' THEN lower(i."summary")
      WHEN 'rank' THEN i."rank"
      WHEN 'key' THEN concat(p."key", '-', to_char(i."number", 'FM0000000000'))
    END END) COLLATE "C" ASC NULLS LAST,
    (CASE WHEN $3 -> 2 ->> 1 = 'desc' THEN CASE $3 -> 2 ->> 0
      WHEN 'due' THEN i."due_date"
      WHEN 'start' THEN i."start_date"
      WHEN 'summary' THEN lower(i."summary")
      WHEN 'rank' THEN i."rank"
      WHEN 'key' THEN concat(p."key", '-', to_char(i."number", 'FM0000000000'))
    END END) COLLATE "C" DESC NULLS LAST,
    (CASE WHEN $3 -> 3 ->> 1 = 'asc' THEN CASE $3 -> 3 ->> 0
      WHEN 'priority' THEN cast(i."priority" AS double precision)
      WHEN 'created' THEN cast(i."created_at" AS double precision)
      WHEN 'updated' THEN cast(i."updated_at" AS double precision)
      WHEN 'resolved' THEN cast(i."resolved_at" AS double precision)
      WHEN 'points' THEN i."points"
      WHEN 'status' THEN cast(st."position" AS double precision)
      WHEN 'type' THEN cast(ty."position" AS double precision)
      WHEN 'assignee' THEN cast($4 ->> i."assignee_id" AS double precision)
    END END) ASC NULLS LAST,
    (CASE WHEN $3 -> 3 ->> 1 = 'desc' THEN CASE $3 -> 3 ->> 0
      WHEN 'priority' THEN cast(i."priority" AS double precision)
      WHEN 'created' THEN cast(i."created_at" AS double precision)
      WHEN 'updated' THEN cast(i."updated_at" AS double precision)
      WHEN 'resolved' THEN cast(i."resolved_at" AS double precision)
      WHEN 'points' THEN i."points"
      WHEN 'status' THEN cast(st."position" AS double precision)
      WHEN 'type' THEN cast(ty."position" AS double precision)
      WHEN 'assignee' THEN cast($4 ->> i."assignee_id" AS double precision)
    END END) DESC NULLS LAST,
    (CASE WHEN $3 -> 3 ->> 1 = 'asc' THEN CASE $3 -> 3 ->> 0
      WHEN 'due' THEN i."due_date"
      WHEN 'start' THEN i."start_date"
      WHEN 'summary' THEN lower(i."summary")
      WHEN 'rank' THEN i."rank"
      WHEN 'key' THEN concat(p."key", '-', to_char(i."number", 'FM0000000000'))
    END END) COLLATE "C" ASC NULLS LAST,
    (CASE WHEN $3 -> 3 ->> 1 = 'desc' THEN CASE $3 -> 3 ->> 0
      WHEN 'due' THEN i."due_date"
      WHEN 'start' THEN i."start_date"
      WHEN 'summary' THEN lower(i."summary")
      WHEN 'rank' THEN i."rank"
      WHEN 'key' THEN concat(p."key", '-', to_char(i."number", 'FM0000000000'))
    END END) COLLATE "C" DESC NULLS LAST,
    i."updated_at" DESC,
    i."id" DESC
  LIMIT $5 OFFSET $6"#
);

pub const QUICK: &str = r#"SELECT jsonb_build_object('id', i."id", 'key', concat(p."key", '-', i."number"),
    'summary', i."summary", 'projectName', p."name", 'resolved', i."resolved_at" IS NOT NULL)
  FROM "issue" i JOIN "project" p ON p."id" = i."project_id"
  WHERE i."project_id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))
    AND (upper(concat(p."key", '-', i."number")) = upper($2)
      OR position(lower($2) in lower(i."summary")) > 0)
  ORDER BY (upper(concat(p."key", '-', i."number")) = upper($2)) DESC,
    (i."resolved_at" IS NULL) DESC, i."updated_at" DESC
  LIMIT $3"#;
