INSERT INTO "desk" ("tenant", "id", "person", "folder", "name", "tags")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, '1', 'file-10', 'Post', false);

INSERT INTO "paper" ("tenant", "id", "file", "version", "name", "folded", "size", "changed", "state", "reason", "turn", "due", "tries", "pages", "print", "picture", "day", "facts", "traits", "told", "wordless")
OVERRIDING SYSTEM VALUE VALUES ('test', 1003, 'file-4', '1', 'c.pdf', 'c.pdf', 813, now(), 'done', NULL, 2, now(), 0, 1, 'bba1a7afd89e0a0080ecfed94645e793e9fa9e7fbda350f3915b35eae0e0a5b6', NULL, '2024-02-01', '{"date": "2024-02-01", "kind": "invoice", "amount": 130900, "number": "4711-08", "sender": "Tischlerei Öhlmann", "doubted": [], "currency": "EUR"}', '[201542282, 234032326, 256604671, 368977183, 585915750, 606882991, 833868522, 1068913874, 1146425779, 1216353492, 1339978146, 1668430803, 1752190891, 1935860319, 2048616235, 2511492273, 2600520171, 2606699451, 3067941474, 3674824581, 4060513846]', 2, false);

INSERT INTO "paper" ("tenant", "id", "file", "version", "name", "folded", "size", "changed", "state", "reason", "turn", "due", "tries", "pages", "print", "picture", "day", "facts", "traits", "told", "wordless")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, 'file-2', '1', 'a.pdf', 'a.pdf', 799, now(), 'done', NULL, 0, now(), 0, 1, 'd78a2881ce5e8ad265bc0b15eaee63d283702b0b017a766a821b9c722da16ada', NULL, '2025-08-18', '{"date": "2025-08-18", "kind": "invoice", "amount": 130900, "number": "HW-2041", "sender": "Hafenwerk GmbH", "doubted": [], "currency": "EUR"}', '[201542282, 231905810, 234032326, 256604671, 368977183, 585915750, 833868522, 1068913874, 1216353492, 1339978146, 1668430803, 1752190891, 1935860319, 2429603105, 2511492273, 3067941474, 3499353578, 3674824581, 3736356392, 3797124657]', 2, false);

INSERT INTO "paper" ("tenant", "id", "file", "version", "name", "folded", "size", "changed", "state", "reason", "turn", "due", "tries", "pages", "print", "picture", "day", "facts", "traits", "told", "wordless")
OVERRIDING SYSTEM VALUE VALUES ('test', 1004, 'file-5', '1', 'd.pdf', 'd.pdf', 800, now(), 'done', NULL, 3, now(), 0, 1, 'a6290ca3fd9b332b51710680319da8435548467ef057a103763d891ecff3f523', NULL, '2024-03-03', '{"date": "2024-03-03", "kind": "invoice", "amount": 130900, "number": null, "sender": "Weberei Lindgren", "doubted": [], "currency": "EUR"}', '[137711702, 201542282, 234032326, 256604671, 368977183, 585915750, 833868522, 923623040, 1068913874, 1216353492, 1339978146, 1668430803, 1752190891, 1935860319, 2048616235, 2511492273, 2549072764, 2935672708, 3067941474, 3215261054, 3674824581]', 2, false);

INSERT INTO "paper" ("tenant", "id", "file", "version", "name", "folded", "size", "changed", "state", "reason", "turn", "due", "tries", "pages", "print", "picture", "day", "facts", "traits", "told", "wordless")
OVERRIDING SYSTEM VALUE VALUES ('test', 1002, 'file-3', '1', 'b.pdf', 'b.pdf', 804, now(), 'done', NULL, 1, now(), 0, 1, 'f9d7b504a7d23b4561bdba7aa6a392e6b676bca549b6bcf0e842a3fd1ac76a8f', NULL, '2025-09-19', '{"date": "2025-09-19", "kind": "invoice", "amount": 130900, "number": "HW-2099", "sender": "Hafenwerk GmbH", "doubted": [], "currency": "EUR"}', '[201542282, 234032326, 256604671, 368977183, 585915750, 833868522, 1068913874, 1216353492, 1339978146, 1668430803, 1702250486, 1752190891, 1935860319, 1970503232, 2429603105, 2511492273, 3067941474, 3534189089, 3674824581, 3797124657]', 2, false);

INSERT INTO "paper" ("tenant", "id", "file", "version", "name", "folded", "size", "changed", "state", "reason", "turn", "due", "tries", "pages", "print", "picture", "day", "facts", "traits", "told", "wordless")
OVERRIDING SYSTEM VALUE VALUES ('test', 1006, 'file-7', '1', 'scan.pdf', 'scan.pdf', 67154, now(), 'reading', NULL, 5, '3015-09-24 12:40:00+02', 1, 2, '3dd50a7e4209c43f7e988e8ac9fadeea53169cdb8723e6d76b91a3cf5d407aa9', 'blob-13', NULL, NULL, NULL, 0, false);

INSERT INTO "paper" ("tenant", "id", "file", "version", "name", "folded", "size", "changed", "state", "reason", "turn", "due", "tries", "pages", "print", "picture", "day", "facts", "traits", "told", "wordless")
OVERRIDING SYSTEM VALUE VALUES ('test', 1007, 'file-9', '', 'lost.pdf', 'lost.pdf', 2052, now(), 'gone', NULL, 5, now(), 0, 0, NULL, NULL, NULL, NULL, NULL, 0, false);

INSERT INTO "paper" ("tenant", "id", "file", "version", "name", "folded", "size", "changed", "state", "reason", "turn", "due", "tries", "pages", "print", "picture", "day", "facts", "traits", "told", "wordless")
OVERRIDING SYSTEM VALUE VALUES ('test', 1005, 'file-6', '1', 'half.pdf', 'half.pdf', 67154, now(), 'reading', NULL, 4, '3015-09-24 12:40:00+02', 1, 2, '3dd50a7e4209c43f7e988e8ac9fadeea53169cdb8723e6d76b91a3cf5d407aa9', NULL, NULL, NULL, NULL, 0, false);

INSERT INTO "document" ("tenant", "id", "person", "paper", "place", "run", "added", "lost", "date", "sender", "kind", "amount", "currency", "number", "settled", "guessed_sender", "guessed_kind", "guessed_tags", "ruled", "taught", "is_stale", "aside", "before", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1004, '1', 1004, 1001, 1, now(), NULL, '2024-03-03', 1011, 1009, 130900, 'EUR', NULL, 'dskant', NULL, NULL, '[]', '[]', now(), false, false, '{"tags": [], "settled": ""}', 5);

INSERT INTO "document" ("tenant", "id", "person", "paper", "place", "run", "added", "lost", "date", "sender", "kind", "amount", "currency", "number", "settled", "guessed_sender", "guessed_kind", "guessed_tags", "ruled", "taught", "is_stale", "aside", "before", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1005, '1', 1005, 1001, 1, now(), NULL, NULL, NULL, NULL, NULL, NULL, NULL, '', NULL, NULL, '[]', '[]', NULL, false, false, NULL, 6);

INSERT INTO "document" ("tenant", "id", "person", "paper", "place", "run", "added", "lost", "date", "sender", "kind", "amount", "currency", "number", "settled", "guessed_sender", "guessed_kind", "guessed_tags", "ruled", "taught", "is_stale", "aside", "before", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1006, '1', 1006, 1001, 1, now(), NULL, NULL, NULL, NULL, NULL, NULL, NULL, '', NULL, NULL, '[]', '[]', NULL, false, false, NULL, 7);

INSERT INTO "document" ("tenant", "id", "person", "paper", "place", "run", "added", "lost", "date", "sender", "kind", "amount", "currency", "number", "settled", "guessed_sender", "guessed_kind", "guessed_tags", "ruled", "taught", "is_stale", "aside", "before", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1003, '1', 1003, 1001, 1, now(), NULL, NULL, NULL, NULL, NULL, NULL, NULL, '', NULL, NULL, '[]', '[]', NULL, false, true, NULL, 4);

INSERT INTO "document" ("tenant", "id", "person", "paper", "place", "run", "added", "lost", "date", "sender", "kind", "amount", "currency", "number", "settled", "guessed_sender", "guessed_kind", "guessed_tags", "ruled", "taught", "is_stale", "aside", "before", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1007, '1', 1007, 0, 1, now(), now(), NULL, 1004, NULL, NULL, NULL, NULL, 's', NULL, NULL, '[]', '[]', now(), false, false, NULL, 8);

INSERT INTO "document" ("tenant", "id", "person", "paper", "place", "run", "added", "lost", "date", "sender", "kind", "amount", "currency", "number", "settled", "guessed_sender", "guessed_kind", "guessed_tags", "ruled", "taught", "is_stale", "aside", "before", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, '1', 1001, 1001, 1, now(), NULL, '2025-08-20', 1005, 1006, 1250, 'CHF', 'N-7', 'dskan', NULL, NULL, '[]', '[1001]', now(), false, false, NULL, 2);

INSERT INTO "document" ("tenant", "id", "person", "paper", "place", "run", "added", "lost", "date", "sender", "kind", "amount", "currency", "number", "settled", "guessed_sender", "guessed_kind", "guessed_tags", "ruled", "taught", "is_stale", "aside", "before", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1002, '1', 1002, 1001, 1, now(), NULL, '2025-09-19', 1008, 1009, 130900, 'EUR', 'HW-2099', 'dskant', NULL, NULL, '[]', '[1002]', now(), false, false, NULL, 3);

INSERT INTO "filing" ("tenant", "id", "person", "folder", "name", "pattern", "language")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, '1', 'file-10', 'Post', '{sender}/{year}/{day} {kind} {number}', 'de');

INSERT INTO "label" ("tenant", "id", "person", "sort", "name", "folded", "code", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, '1', 'tag', 'Garage', 'garage', NULL, 9);

INSERT INTO "label" ("tenant", "id", "person", "sort", "name", "folded", "code", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1002, '1', 'tag', 'Reifen', 'reifen', NULL, 10);

INSERT INTO "label" ("tenant", "id", "person", "sort", "name", "folded", "code", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1003, '1', 'tag', 'Haus', 'haus', NULL, 11);

INSERT INTO "label" ("tenant", "id", "person", "sort", "name", "folded", "code", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1004, '1', 'sender', 'Stadtwerk', 'stadtwerk', NULL, 12);

INSERT INTO "label" ("tenant", "id", "person", "sort", "name", "folded", "code", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1005, '1', 'sender', 'Autohaus', 'autohaus', NULL, 13);

INSERT INTO "label" ("tenant", "id", "person", "sort", "name", "folded", "code", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1006, '1', 'kind', 'Werkstatt', 'werkstatt', NULL, 14);

INSERT INTO "label" ("tenant", "id", "person", "sort", "name", "folded", "code", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1007, '1', 'tag', 'Auto', 'auto', NULL, 15);

INSERT INTO "label" ("tenant", "id", "person", "sort", "name", "folded", "code", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1008, '1', 'sender', 'Hafenwerk GmbH', 'hafenwerk gmbh', NULL, 16);

INSERT INTO "label" ("tenant", "id", "person", "sort", "name", "folded", "code", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1009, '1', 'kind', '', ':invoice', 'invoice', 17);

INSERT INTO "label" ("tenant", "id", "person", "sort", "name", "folded", "code", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1010, '1', 'tag', 'Zuletzt', 'zuletzt', NULL, NULL);

INSERT INTO "label" ("tenant", "id", "person", "sort", "name", "folded", "code", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1011, '1', 'sender', 'Weberei Lindgren', 'weberei lindgren', NULL, NULL);

INSERT INTO "marks" ("tenant", "id", "person", "last")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, '1', 18);

INSERT INTO "past" ("tenant", "id", "person", "made", "held")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, '1', now(), '[{"id": 1001, "date": "2025-08-20", "kind": 1006, "tags": [1001, 1007], "amount": 1250, "number": "N-7", "sender": 1005, "settled": "dskan", "currency": "CHF"}, {"id": 1002, "date": "2025-09-19", "kind": 1009, "tags": [], "amount": 130900, "number": "HW-2099", "sender": 1008, "settled": "dskant", "currency": "EUR"}]');

INSERT INTO "source" ("tenant", "id", "person", "folder", "name", "run", "is_open", "due", "walked", "is_out")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, '1', 'file-1', 'Letters', 1, false, now(), now(), false);

INSERT INTO "source" ("tenant", "id", "person", "folder", "name", "run", "is_open", "due", "walked", "is_out")
OVERRIDING SYSTEM VALUE VALUES ('test', 1002, '1', 'file-8', 'Away', 1, false, now(), now(), false);

INSERT INTO "source" ("tenant", "id", "person", "folder", "name", "run", "is_open", "due", "walked", "is_out")
OVERRIDING SYSTEM VALUE VALUES ('test', 1003, '1', 'file-10', 'Post', 1, false, now(), now(), false);

INSERT INTO "place" ("tenant", "id", "source", "person", "folder", "parent", "name", "run", "listed", "after", "mixed", "checked", "others", "asked")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, 1001, '1', 'file-1', NULL, 'Letters', 1, 1, NULL, false, '1970-01-01 01:00:00+01', 0, NULL);

INSERT INTO "place" ("tenant", "id", "source", "person", "folder", "parent", "name", "run", "listed", "after", "mixed", "checked", "others", "asked")
OVERRIDING SYSTEM VALUE VALUES ('test', 1003, 1003, '1', 'file-10', NULL, 'Post', 1, 1, NULL, false, '1970-01-01 01:00:00+01', 0, NULL);

INSERT INTO "place" ("tenant", "id", "source", "person", "folder", "parent", "name", "run", "listed", "after", "mixed", "checked", "others", "asked")
OVERRIDING SYSTEM VALUE VALUES ('test', 1002, 1002, '1', 'file-8', NULL, 'Away', 1, 1, NULL, true, '1970-01-01 01:00:00+01', 0, NULL);

INSERT INTO "rule" ("tenant", "id", "person", "sender", "words", "kind", "tag")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, '1', NULL, 'Bremsen', NULL, 1001);

INSERT INTO "rule" ("tenant", "id", "person", "sender", "words", "kind", "tag")
OVERRIDING SYSTEM VALUE VALUES ('test', 1002, '1', NULL, 'Winterreifen', NULL, 1002);

INSERT INTO "sheet" ("tenant", "id", "paper", "number", "state", "text", "folded", "sure")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, 1001, 0, 'text', 'Hafenwerk GmbH
Frau Käthe Süßmilch
Rechnungsdatum: 18.08.2025
Rechnung Nr. HW-2041
Sehr geehrte Damen und Herren,
Reparatur der Bremsen
Gesamtbetrag 1.309,00 EUR
Mit freundlichen Grüßen
Hafenwerk GmbH', 'hafenwerk gmbh frau kathe sussmilch rechnungsdatum: 18.08.2025 rechnung nr. hw-2041 sehr geehrte damen und herren, reparatur der bremsen gesamtbetrag 1.309,00 eur mit freundlichen grussen hafenwerk gmbh', NULL);

INSERT INTO "sheet" ("tenant", "id", "paper", "number", "state", "text", "folded", "sure")
OVERRIDING SYSTEM VALUE VALUES ('test', 1002, 1002, 0, 'text', 'Hafenwerk GmbH
Frau Käthe Süßmilch
Rechnungsdatum: 19.09.2025
Rechnung Nr. HW-2099
Sehr geehrte Damen und Herren,
neue Winterreifen bestellt
Gesamtbetrag 1.309,00 EUR
Mit freundlichen Grüßen
Hafenwerk GmbH', 'hafenwerk gmbh frau kathe sussmilch rechnungsdatum: 19.09.2025 rechnung nr. hw-2099 sehr geehrte damen und herren, neue winterreifen bestellt gesamtbetrag 1.309,00 eur mit freundlichen grussen hafenwerk gmbh', NULL);

INSERT INTO "sheet" ("tenant", "id", "paper", "number", "state", "text", "folded", "sure")
OVERRIDING SYSTEM VALUE VALUES ('test', 1003, 1003, 0, 'text', 'Tischlerei Öhlmann
Frau Käthe Süßmilch
Rechnungsdatum: 01.02.2024
Rechnung Nr. 4711-08
Sehr geehrte Damen und Herren,
ein Schrank aus Eiche
Gesamtbetrag 1.309,00 EUR
Mit freundlichen Grüßen
Tischlerei Öhlmann', 'tischlerei ohlmann frau kathe sussmilch rechnungsdatum: 01.02.2024 rechnung nr. 4711-08 sehr geehrte damen und herren, ein schrank aus eiche gesamtbetrag 1.309,00 eur mit freundlichen grussen tischlerei ohlmann', NULL);

INSERT INTO "sheet" ("tenant", "id", "paper", "number", "state", "text", "folded", "sure")
OVERRIDING SYSTEM VALUE VALUES ('test', 1004, 1004, 0, 'text', 'Weberei Lindgren
Frau Käthe Süßmilch
Rechnungsdatum: 03.03.2024
Rechnung Nr. WL-5
Sehr geehrte Damen und Herren,
zwei Decken aus Wolle
Gesamtbetrag 1.309,00 EUR
Mit freundlichen Grüßen
Weberei Lindgren', 'weberei lindgren frau kathe sussmilch rechnungsdatum: 03.03.2024 rechnung nr. wl-5 sehr geehrte damen und herren, zwei decken aus wolle gesamtbetrag 1.309,00 eur mit freundlichen grussen weberei lindgren', NULL);

INSERT INTO "sheet" ("tenant", "id", "paper", "number", "state", "text", "folded", "sure")
OVERRIDING SYSTEM VALUE VALUES ('test', 1005, 1005, 0, 'text', 'Stadtwerke Möwenbucht
Frau Käthe Süßmilch
Änderung Ihres Vertrages Nr. 4711-08
Der neue Grundpreis beträgt 11,90 Euro im Monat.
Mit freundlichen Grüßen, Björn Ölmann', 'stadtwerke mowenbucht frau kathe sussmilch anderung ihres vertrages nr. 4711-08 der neue grundpreis betragt 11,90 euro im monat. mit freundlichen grussen, bjorn olmann', NULL);

INSERT INTO "sheet" ("tenant", "id", "paper", "number", "state", "text", "folded", "sure")
OVERRIDING SYSTEM VALUE VALUES ('test', 1008, 1006, 0, 'text', 'Stadtwerke Möwenbucht
Frau Käthe Süßmilch
Änderung Ihres Vertrages Nr. 4711-08
Der neue Grundpreis beträgt 11,90 Euro im Monat.
Mit freundlichen Grüßen, Björn Ölmann', 'stadtwerke mowenbucht frau kathe sussmilch anderung ihres vertrages nr. 4711-08 der neue grundpreis betragt 11,90 euro im monat. mit freundlichen grussen, bjorn olmann', NULL);

INSERT INTO "sheet" ("tenant", "id", "paper", "number", "state", "text", "folded", "sure")
OVERRIDING SYSTEM VALUE VALUES ('test', 1009, 1006, 1, 'scan', '', '', NULL);

INSERT INTO "tagged" ("tenant", "id", "document", "label")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, 1001, 1001);

INSERT INTO "tagged" ("tenant", "id", "document", "label")
OVERRIDING SYSTEM VALUE VALUES ('test', 1003, 1007, 1003);

INSERT INTO "tagged" ("tenant", "id", "document", "label")
OVERRIDING SYSTEM VALUE VALUES ('test', 1004, 1001, 1007);

INSERT INTO "tagged" ("tenant", "id", "document", "label")
OVERRIDING SYSTEM VALUE VALUES ('test', 1005, 1001, 1010);

INSERT INTO "tagged" ("tenant", "id", "document", "label")
OVERRIDING SYSTEM VALUE VALUES ('test', 1006, 1002, 1010);

INSERT INTO "view" ("tenant", "id", "person", "name", "wanted", "mark")
OVERRIDING SYSTEM VALUE VALUES ('test', 1001, '1', 'Autos', '{"to": null, "tag": null, "from": "2025-01-01", "kind": null, "part": null, "show": "open", "class": null, "order": "name", "place": null, "words": "Bremsen", "sender": null}', 18);
