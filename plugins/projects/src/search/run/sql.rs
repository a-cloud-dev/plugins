pub const COUNT: &str = r#"SELECT count(*) FROM "issue" i
  JOIN "project" p ON p."id" = i."project_id"
  JOIN "issue_type" ty ON ty."id" = i."type_id"
  JOIN "status" st ON st."id" = i."status_id"
  LEFT JOIN "sprint" sp ON sp."id" = i."sprint_id"
  LEFT JOIN "issue" par ON par."id" = i."parent_id"
  WHERE i."project_id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))
    AND EXISTS (SELECT 1 FROM jsonb_array_elements($2) AS d WHERE NOT EXISTS (
      SELECT 1 FROM jsonb_array_elements(d."value") AS c
      WHERE COALESCE(CASE c."value" ->> 'f'
          WHEN 'project' THEN lower(p."key") IN (SELECT jsonb_array_elements_text(c."value" -> 'v')) OR lower(p."name") IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'key' THEN lower(concat(p."key", '-', i."number")) IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'type' THEN lower(ty."name") IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'status' THEN lower(st."name") IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'category' THEN st."category" IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'assignee' THEN i."assignee_id" IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'reporter' THEN i."reporter_id" IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'watcher' THEN EXISTS (SELECT 1 FROM "watcher" w WHERE w."issue_id" = i."id" AND w."user_id" IN (SELECT jsonb_array_elements_text(c."value" -> 'v')))
          WHEN 'label' THEN EXISTS (SELECT 1 FROM jsonb_array_elements_text(i."labels") AS l WHERE lower(l."value") IN (SELECT jsonb_array_elements_text(c."value" -> 'v')))
          WHEN 'component' THEN EXISTS (SELECT 1 FROM "issue_component" x JOIN "component" y ON y."id" = x."component_id" WHERE x."issue_id" = i."id" AND lower(y."name") IN (SELECT jsonb_array_elements_text(c."value" -> 'v')))
          WHEN 'fixversion' THEN EXISTS (SELECT 1 FROM "issue_version" x JOIN "fix_version" y ON y."id" = x."version_id" WHERE x."issue_id" = i."id" AND lower(y."name") IN (SELECT jsonb_array_elements_text(c."value" -> 'v')))
          WHEN 'parent' THEN lower(concat(p."key", '-', par."number")) IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'sprint' THEN lower(sp."name") IN (SELECT jsonb_array_elements_text(c."value" -> 'v')) OR (cast(c."value" ->> 'u' AS boolean) AND sp."state" = 'active')
          WHEN 'resolution' THEN lower(i."resolution") IN (SELECT jsonb_array_elements_text(c."value" -> 'v')) OR (cast(c."value" ->> 'u' AS boolean) AND i."resolution" IS NULL)
          WHEN 'no_assignee' THEN i."assignee_id" IS NULL
          WHEN 'no_reporter' THEN i."reporter_id" IS NULL
          WHEN 'no_labels' THEN jsonb_array_length(i."labels") = 0
          WHEN 'no_component' THEN NOT EXISTS (SELECT 1 FROM "issue_component" x WHERE x."issue_id" = i."id")
          WHEN 'no_fixversion' THEN NOT EXISTS (SELECT 1 FROM "issue_version" x WHERE x."issue_id" = i."id")
          WHEN 'no_sprint' THEN i."sprint_id" IS NULL
          WHEN 'no_due' THEN i."due_date" IS NULL
          WHEN 'no_start' THEN i."start_date" IS NULL
          WHEN 'no_resolved' THEN i."resolved_at" IS NULL
          WHEN 'no_resolution' THEN i."resolution" IS NULL
          WHEN 'no_parent' THEN i."parent_id" IS NULL
          WHEN 'no_points' THEN i."points" IS NULL
          WHEN 'no_description' THEN i."description_text" = ''
          WHEN 'no_watcher' THEN NOT EXISTS (SELECT 1 FROM "watcher" w WHERE w."issue_id" = i."id")
          WHEN 'has_summary' THEN EXISTS (SELECT 1 FROM jsonb_array_elements_text(c."value" -> 'v') AS n WHERE position(n."value" in lower(i."summary")) > 0)
          WHEN 'has_description' THEN EXISTS (SELECT 1 FROM jsonb_array_elements_text(c."value" -> 'v') AS n WHERE position(n."value" in lower(i."description_text")) > 0)
          WHEN 'has_text' THEN EXISTS (SELECT 1 FROM jsonb_array_elements_text(c."value" -> 'v') AS n WHERE position(n."value" in lower(i."summary")) > 0 OR position(n."value" in lower(i."description_text")) > 0 OR EXISTS (SELECT 1 FROM "comment" m WHERE m."issue_id" = i."id" AND position(n."value" in lower(m."body_text")) > 0))
          WHEN 'priority' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."priority" > cast(g."value" ->> 0 AS double precision) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."priority" = cast(g."value" ->> 0 AS double precision))) AND (i."priority" < cast(g."value" ->> 1 AS double precision) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."priority" = cast(g."value" ->> 1 AS double precision))))
          WHEN 'points' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."points" > cast(g."value" ->> 0 AS double precision) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."points" = cast(g."value" ->> 0 AS double precision))) AND (i."points" < cast(g."value" ->> 1 AS double precision) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."points" = cast(g."value" ->> 1 AS double precision))))
          WHEN 'created' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."created_at" > cast(g."value" ->> 0 AS double precision) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."created_at" = cast(g."value" ->> 0 AS double precision))) AND (i."created_at" < cast(g."value" ->> 1 AS double precision) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."created_at" = cast(g."value" ->> 1 AS double precision))))
          WHEN 'updated' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."updated_at" > cast(g."value" ->> 0 AS double precision) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."updated_at" = cast(g."value" ->> 0 AS double precision))) AND (i."updated_at" < cast(g."value" ->> 1 AS double precision) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."updated_at" = cast(g."value" ->> 1 AS double precision))))
          WHEN 'resolved' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."resolved_at" > cast(g."value" ->> 0 AS double precision) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."resolved_at" = cast(g."value" ->> 0 AS double precision))) AND (i."resolved_at" < cast(g."value" ->> 1 AS double precision) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."resolved_at" = cast(g."value" ->> 1 AS double precision))))
          WHEN 'due' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."due_date" COLLATE "C" > cast(g."value" ->> 0 AS text) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."due_date" COLLATE "C" = cast(g."value" ->> 0 AS text))) AND (i."due_date" COLLATE "C" < cast(g."value" ->> 1 AS text) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."due_date" COLLATE "C" = cast(g."value" ->> 1 AS text))))
          WHEN 'start' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."start_date" COLLATE "C" > cast(g."value" ->> 0 AS text) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."start_date" COLLATE "C" = cast(g."value" ->> 0 AS text))) AND (i."start_date" COLLATE "C" < cast(g."value" ->> 1 AS text) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."start_date" COLLATE "C" = cast(g."value" ->> 1 AS text))))
        END, FALSE) = cast(c."value" ->> 'neg' AS boolean)))"#;

pub const PAGE: &str = r#"SELECT i."id" FROM "issue" i
  JOIN "project" p ON p."id" = i."project_id"
  JOIN "issue_type" ty ON ty."id" = i."type_id"
  JOIN "status" st ON st."id" = i."status_id"
  LEFT JOIN "sprint" sp ON sp."id" = i."sprint_id"
  LEFT JOIN "issue" par ON par."id" = i."parent_id"
  WHERE i."project_id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))
    AND EXISTS (SELECT 1 FROM jsonb_array_elements($2) AS d WHERE NOT EXISTS (
      SELECT 1 FROM jsonb_array_elements(d."value") AS c
      WHERE COALESCE(CASE c."value" ->> 'f'
          WHEN 'project' THEN lower(p."key") IN (SELECT jsonb_array_elements_text(c."value" -> 'v')) OR lower(p."name") IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'key' THEN lower(concat(p."key", '-', i."number")) IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'type' THEN lower(ty."name") IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'status' THEN lower(st."name") IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'category' THEN st."category" IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'assignee' THEN i."assignee_id" IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'reporter' THEN i."reporter_id" IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'watcher' THEN EXISTS (SELECT 1 FROM "watcher" w WHERE w."issue_id" = i."id" AND w."user_id" IN (SELECT jsonb_array_elements_text(c."value" -> 'v')))
          WHEN 'label' THEN EXISTS (SELECT 1 FROM jsonb_array_elements_text(i."labels") AS l WHERE lower(l."value") IN (SELECT jsonb_array_elements_text(c."value" -> 'v')))
          WHEN 'component' THEN EXISTS (SELECT 1 FROM "issue_component" x JOIN "component" y ON y."id" = x."component_id" WHERE x."issue_id" = i."id" AND lower(y."name") IN (SELECT jsonb_array_elements_text(c."value" -> 'v')))
          WHEN 'fixversion' THEN EXISTS (SELECT 1 FROM "issue_version" x JOIN "fix_version" y ON y."id" = x."version_id" WHERE x."issue_id" = i."id" AND lower(y."name") IN (SELECT jsonb_array_elements_text(c."value" -> 'v')))
          WHEN 'parent' THEN lower(concat(p."key", '-', par."number")) IN (SELECT jsonb_array_elements_text(c."value" -> 'v'))
          WHEN 'sprint' THEN lower(sp."name") IN (SELECT jsonb_array_elements_text(c."value" -> 'v')) OR (cast(c."value" ->> 'u' AS boolean) AND sp."state" = 'active')
          WHEN 'resolution' THEN lower(i."resolution") IN (SELECT jsonb_array_elements_text(c."value" -> 'v')) OR (cast(c."value" ->> 'u' AS boolean) AND i."resolution" IS NULL)
          WHEN 'no_assignee' THEN i."assignee_id" IS NULL
          WHEN 'no_reporter' THEN i."reporter_id" IS NULL
          WHEN 'no_labels' THEN jsonb_array_length(i."labels") = 0
          WHEN 'no_component' THEN NOT EXISTS (SELECT 1 FROM "issue_component" x WHERE x."issue_id" = i."id")
          WHEN 'no_fixversion' THEN NOT EXISTS (SELECT 1 FROM "issue_version" x WHERE x."issue_id" = i."id")
          WHEN 'no_sprint' THEN i."sprint_id" IS NULL
          WHEN 'no_due' THEN i."due_date" IS NULL
          WHEN 'no_start' THEN i."start_date" IS NULL
          WHEN 'no_resolved' THEN i."resolved_at" IS NULL
          WHEN 'no_resolution' THEN i."resolution" IS NULL
          WHEN 'no_parent' THEN i."parent_id" IS NULL
          WHEN 'no_points' THEN i."points" IS NULL
          WHEN 'no_description' THEN i."description_text" = ''
          WHEN 'no_watcher' THEN NOT EXISTS (SELECT 1 FROM "watcher" w WHERE w."issue_id" = i."id")
          WHEN 'has_summary' THEN EXISTS (SELECT 1 FROM jsonb_array_elements_text(c."value" -> 'v') AS n WHERE position(n."value" in lower(i."summary")) > 0)
          WHEN 'has_description' THEN EXISTS (SELECT 1 FROM jsonb_array_elements_text(c."value" -> 'v') AS n WHERE position(n."value" in lower(i."description_text")) > 0)
          WHEN 'has_text' THEN EXISTS (SELECT 1 FROM jsonb_array_elements_text(c."value" -> 'v') AS n WHERE position(n."value" in lower(i."summary")) > 0 OR position(n."value" in lower(i."description_text")) > 0 OR EXISTS (SELECT 1 FROM "comment" m WHERE m."issue_id" = i."id" AND position(n."value" in lower(m."body_text")) > 0))
          WHEN 'priority' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."priority" > cast(g."value" ->> 0 AS double precision) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."priority" = cast(g."value" ->> 0 AS double precision))) AND (i."priority" < cast(g."value" ->> 1 AS double precision) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."priority" = cast(g."value" ->> 1 AS double precision))))
          WHEN 'points' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."points" > cast(g."value" ->> 0 AS double precision) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."points" = cast(g."value" ->> 0 AS double precision))) AND (i."points" < cast(g."value" ->> 1 AS double precision) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."points" = cast(g."value" ->> 1 AS double precision))))
          WHEN 'created' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."created_at" > cast(g."value" ->> 0 AS double precision) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."created_at" = cast(g."value" ->> 0 AS double precision))) AND (i."created_at" < cast(g."value" ->> 1 AS double precision) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."created_at" = cast(g."value" ->> 1 AS double precision))))
          WHEN 'updated' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."updated_at" > cast(g."value" ->> 0 AS double precision) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."updated_at" = cast(g."value" ->> 0 AS double precision))) AND (i."updated_at" < cast(g."value" ->> 1 AS double precision) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."updated_at" = cast(g."value" ->> 1 AS double precision))))
          WHEN 'resolved' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."resolved_at" > cast(g."value" ->> 0 AS double precision) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."resolved_at" = cast(g."value" ->> 0 AS double precision))) AND (i."resolved_at" < cast(g."value" ->> 1 AS double precision) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."resolved_at" = cast(g."value" ->> 1 AS double precision))))
          WHEN 'due' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."due_date" COLLATE "C" > cast(g."value" ->> 0 AS text) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."due_date" COLLATE "C" = cast(g."value" ->> 0 AS text))) AND (i."due_date" COLLATE "C" < cast(g."value" ->> 1 AS text) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."due_date" COLLATE "C" = cast(g."value" ->> 1 AS text))))
          WHEN 'start' THEN EXISTS (SELECT 1 FROM jsonb_array_elements(c."value" -> 'r') AS g WHERE (i."start_date" COLLATE "C" > cast(g."value" ->> 0 AS text) OR (NOT cast(g."value" ->> 2 AS boolean) AND i."start_date" COLLATE "C" = cast(g."value" ->> 0 AS text))) AND (i."start_date" COLLATE "C" < cast(g."value" ->> 1 AS text) OR (NOT cast(g."value" ->> 3 AS boolean) AND i."start_date" COLLATE "C" = cast(g."value" ->> 1 AS text))))
        END, FALSE) = cast(c."value" ->> 'neg' AS boolean)))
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
  LIMIT $5 OFFSET $6"#;

pub const QUICK: &str = r#"SELECT jsonb_build_object('id', i."id", 'key', concat(p."key", '-', i."number"),
    'summary', i."summary", 'projectName', p."name", 'resolved', i."resolved_at" IS NOT NULL)
  FROM "issue" i JOIN "project" p ON p."id" = i."project_id"
  WHERE i."project_id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))
    AND (upper(concat(p."key", '-', i."number")) = upper($2)
      OR position(lower($2) in lower(i."summary")) > 0)
  ORDER BY (upper(concat(p."key", '-', i."number")) = upper($2)) DESC,
    (i."resolved_at" IS NULL) DESC, i."updated_at" DESC
  LIMIT $3"#;
