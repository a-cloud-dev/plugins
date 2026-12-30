UPDATE "view" SET "wanted" = ("wanted" - 'field' - 'holds' - 'least' - 'most') || jsonb_build_object('own',
    concat("wanted"->>'field', ',',
        replace(replace(replace(coalesce("wanted"->>'holds', ''), '%', '%25'), ',', '%2C'), ';', '%3B'), ',',
        coalesce("wanted"->>'least', ''), ',', coalesce("wanted"->>'most', ''), ','))
WHERE "wanted"->>'field' IS NOT NULL;
