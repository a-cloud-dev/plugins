pub const QUICK: &str = concat!(
    r#"SELECT jsonb_build_object('id', f."id", 'key', f."key",
    'summary', f."summary", 'projectName', f."name", 'resolved', f."resolved")
  FROM (SELECT i."id", i."number", i."summary", i."old_key", p."name", i."updated_at",
      concat(p."key", '-', i."number") AS "key", i."resolved_at" IS NOT NULL AS "resolved"
    FROM "issue" i JOIN "project" p ON p."id" = i."project_id"
    WHERE i."archived_at" IS NULL AND i."project_id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#,
    seen!("i", "$1"),
    r#") f
  WHERE position(upper($2) in f."key") = 1 OR position(lower($2) in lower(f."summary")) > 0
    OR f."old_key" = upper($2)
  ORDER BY (f."key" = upper($2)) DESC, (coalesce(f."old_key", '') = upper($2)) DESC, (position(upper($2) in f."key") = 1) DESC,
    f."resolved", f."updated_at" DESC, f."number" DESC
  LIMIT $3"#
);
