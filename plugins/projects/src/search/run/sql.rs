macro_rules! by_number {
    ($at:literal, $way:literal, $word:literal) => {
        concat!(
            "(CASE WHEN $3 -> ",
            $at,
            " ->> 1 = '",
            $way,
            "' THEN CASE $3 -> ",
            $at,
            " ->> 0
      WHEN 'priority' THEN cast(i.\"priority\" AS double precision)
      WHEN 'created' THEN cast(i.\"created_at\" AS double precision)
      WHEN 'updated' THEN cast(i.\"updated_at\" AS double precision)
      WHEN 'resolved' THEN cast(i.\"resolved_at\" AS double precision)
      WHEN 'points' THEN i.\"points\"
      WHEN 'estimate' THEN cast(i.\"original_estimate\" AS double precision)
      WHEN 'remaining' THEN cast(i.\"remaining_estimate\" AS double precision)
      WHEN 'votes' THEN (SELECT cast(count(*) AS double precision) FROM \"vote\" v WHERE v.\"issue_id\" = i.\"id\")
      WHEN 'watchers' THEN (SELECT cast(count(*) AS double precision) FROM \"watcher\" w WHERE w.\"issue_id\" = i.\"id\")
      WHEN 'viewed' THEN (SELECT cast(max(w.\"viewed_at\") AS double precision) FROM \"issue_view\" w
        WHERE w.\"issue_id\" = i.\"id\" AND w.\"user_id\" = $3 -> ",
            $at,
            " ->> 2)
      WHEN 'status' THEN cast(st.\"position\" AS double precision)
      WHEN 'type' THEN cast(ty.\"position\" AS double precision)
      WHEN 'assignee' THEN cast($4 ->> i.\"assignee_id\" AS double precision)
      WHEN 'own' THEN (SELECT cast(v.\"value\" #>> '{}' AS double precision)
        FROM \"issue_value\" v JOIN \"custom_field\" f ON f.\"id\" = v.\"field_id\" AND f.\"kind\" = 'number' WHERE v.\"issue_id\" = i.\"id\" AND v.\"field_id\" IN (SELECT cast(jsonb_array_elements_text($3 -> ",
            $at,
            " -> 2) AS bigint)) LIMIT 1)
    END END) ",
            $word,
            " NULLS LAST,\n    "
        )
    };
}

macro_rules! by_text {
    ($at:literal, $way:literal, $word:literal) => {
        concat!(
            "(CASE WHEN $3 -> ",
            $at,
            " ->> 1 = '",
            $way,
            "' THEN CASE $3 -> ",
            $at,
            " ->> 0
      WHEN 'due' THEN i.\"due_date\"
      WHEN 'start' THEN i.\"start_date\"
      WHEN 'summary' THEN lower(i.\"summary\")
      WHEN 'project' THEN p.\"key\"
      WHEN 'resolution' THEN lower(i.\"resolution\")
      WHEN 'rank' THEN i.\"rank\"
      WHEN 'own' THEN (SELECT lower(v.\"value\" #>> '{}') FROM \"issue_value\" v
        WHERE v.\"issue_id\" = i.\"id\" AND v.\"field_id\" IN (SELECT cast(jsonb_array_elements_text($3 -> ",
            $at,
            " -> 2) AS bigint)) LIMIT 1)
      WHEN 'key' THEN concat(p.\"key\", '-', to_char(i.\"number\", 'FM0000000000'))
    END END) COLLATE \"C\" ",
            $word,
            " NULLS LAST,\n    "
        )
    };
}

macro_rules! ordered {
    ($at:literal) => {
        concat!(
            by_number!($at, "asc", "ASC"),
            by_number!($at, "desc", "DESC"),
            by_text!($at, "asc", "ASC"),
            by_text!($at, "desc", "DESC")
        )
    };
}

macro_rules! scope {
    () => {
        concat!(
            " WHERE i.\"project_id\" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))",
            seen!("i", "$1"),
            " AND "
        )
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
    " ORDER BY ",
    ordered!("0"),
    ordered!("1"),
    ordered!("2"),
    ordered!("3"),
    r#"i."updated_at" DESC, i."id" DESC LIMIT $5 OFFSET $6"#
);

macro_rules! group {
    ($by:literal) => {
        concat!(
            "CASE ",
            $by,
            r#" WHEN 'status' THEN st."name" WHEN 'type' THEN ty."name"
    WHEN 'priority' THEN cast(i."priority" AS text) WHEN 'project' THEN p."name"
    WHEN 'sprint' THEN coalesce((SELECT s."name" FROM "sprint" s WHERE s."id" = i."sprint_id"), '')
    ELSE coalesce(i."assignee_id", '') END"#
        )
    };
}

macro_rules! described {
    () => {
        r#" FROM "issue" i JOIN "issue_type" ty ON ty."id" = i."type_id"
  JOIN "status" st ON st."id" = i."status_id"
  JOIN "project" p ON p."id" = i."project_id""#
    };
}

pub const CROSSED: &str = concat!(
    "SELECT ",
    group!("$3"),
    ", ",
    group!("$4"),
    ", count(*)",
    described!(),
    scope!(),
    matching!("$2"),
    " GROUP BY 1, 2 LIMIT 2000"
);

pub const FLOWING: &str = concat!(
    r#"WITH "hit" AS (SELECT i."created_at" AS "made", i."resolved_at" AS "closed" FROM "issue" i"#,
    scope!(),
    matching!("$2"),
    r#") SELECT "week", count(*) FILTER (WHERE "new"), count(*) FILTER (WHERE NOT "new")
  FROM (SELECT ("made" - $3) / 604800 AS "week", true AS "new" FROM "hit" WHERE "made" >= $3
    UNION ALL SELECT ("closed" - $3) / 604800, false FROM "hit" WHERE "closed" >= $3) c
  GROUP BY "week""#
);

pub const SPRINTS: &str = concat!(
    r#"SELECT s."id", s."name", p."name", s."ends_at", count(*), count(i."resolved_at"),
  coalesce(sum(i."points"), 0), coalesce(sum(i."points") FILTER (WHERE i."resolved_at" IS NOT NULL), 0)
  FROM "issue" i JOIN "sprint" s ON s."id" = i."sprint_id" AND s."state" = 'active'
  JOIN "project" p ON p."id" = s."project_id""#,
    scope!(),
    matching!("$2"),
    r#" GROUP BY s."id", s."name", p."name", s."ends_at" ORDER BY s."ends_at", s."id" LIMIT 20"#
);

pub const GROUPED: &str = concat!(
    "SELECT ",
    group!("$3"),
    ", count(*)",
    described!(),
    scope!(),
    matching!("$2"),
    " GROUP BY 1 ORDER BY 2 DESC, 1"
);

pub const SPREAD: &str = concat!(
    r#"WITH "hit" AS (SELECT i."id", i."labels""#,
    described!(),
    scope!(),
    matching!("$2"),
    r#"), "part" AS (
    SELECT jsonb_array_elements_text(CASE WHEN "labels" = '[]' THEN '[""]'::jsonb ELSE "labels" END) AS "word"
      FROM "hit" WHERE $3 = 'labels'
    UNION ALL SELECT c."name" FROM "issue_component" b JOIN "component" c ON c."id" = b."component_id"
      WHERE $3 = 'component' AND b."issue_id" IN (SELECT "id" FROM "hit")
    UNION ALL SELECT '' FROM "hit" WHERE $3 = 'component' AND "id" NOT IN (SELECT "issue_id" FROM "issue_component")
    UNION ALL SELECT f."name" FROM "issue_version" v JOIN "fix_version" f ON f."id" = v."version_id"
      WHERE $3 = 'fixVersion' AND v."issue_id" IN (SELECT "id" FROM "hit")
    UNION ALL SELECT '' FROM "hit" WHERE $3 = 'fixVersion' AND "id" NOT IN (SELECT "issue_id" FROM "issue_version"))
  SELECT "word", count(*) FROM "part" GROUP BY 1 ORDER BY 2 DESC, 1 LIMIT 2000"#
);

pub const AGES: &str = concat!(
    r#"WITH "hit" AS (SELECT i."created_at" AS "made", i."resolved_at" AS "closed" FROM "issue" i"#,
    scope!(),
    matching!("$2"),
    r#") SELECT "week", count(*), cast(avg("end" - "made") / 86400.0 AS double precision)
  FROM (SELECT cast("n" AS bigint) AS "week", $3 + (cast("n" AS bigint) + 1) * 604800 AS "end"
    FROM jsonb_array_elements_text('[0,1,2,3,4,5,6,7]'::jsonb) "n") w
  JOIN "hit" ON "made" < "end" AND ("closed" IS NULL OR "closed" >= "end")
  GROUP BY "week""#
);

pub const SOLVED: &str = concat!(
    r#"SELECT (i."resolved_at" - $3) / 604800 AS "week", count(*),
  cast(avg(i."resolved_at" - i."created_at") / 86400.0 AS double precision) FROM "issue" i"#,
    scope!(),
    matching!("$2"),
    r#" AND i."resolved_at" >= $3 GROUP BY 1"#
);

pub const STAYS: &str = concat!(
    r#"WITH "hit" AS (SELECT i."id" FROM "issue" i"#,
    scope!(),
    matching!("$2"),
    r#"), "stay" AS (SELECT l."issue_id", l."status_id", l."at" AS "since",
      lead(l."at") OVER (PARTITION BY l."issue_id" ORDER BY l."at", l."id") AS "until"
    FROM "status_log" l JOIN "hit" h ON h."id" = l."issue_id")
  SELECT s."name", count(DISTINCT y."issue_id"),
    cast(sum(coalesce(y."until", $4) - y."since") / 86400.0 / count(DISTINCT y."issue_id") AS double precision)
  FROM "stay" y JOIN "status" s ON s."id" = y."status_id"
  WHERE s."category" <> 'done' AND (y."until" IS NULL OR y."until" >= $3)
  GROUP BY s."name", s."category"
  ORDER BY CASE s."category" WHEN 'todo' THEN 0 ELSE 1 END, min(s."position"), s."name" LIMIT 20"#
);

pub const AHEAD: &str = concat!(
    r#"SELECT f."id", f."name", p."name", p."key", f."release_date", count(*), count(i."resolved_at")
  FROM "issue" i JOIN "issue_version" h ON h."issue_id" = i."id"
  JOIN "fix_version" f ON f."id" = h."version_id" AND NOT f."released" AND NOT f."archived"
  JOIN "project" p ON p."id" = f."project_id""#,
    scope!(),
    matching!("$2"),
    r#" GROUP BY f."id", f."name", p."name", p."key", f."release_date"
  ORDER BY f."release_date" NULLS LAST, f."id" LIMIT 20"#
);

pub const LATEST: &str = concat!(
    r#"SELECT i."id" FROM "issue" i"#,
    scope!(),
    matching!("$2"),
    r#" ORDER BY i."updated_at" DESC, i."id" DESC LIMIT 20"#
);
