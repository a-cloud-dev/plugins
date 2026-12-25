# Status of Mail, 2026-12-25: round done

**Still worse than Gmail:** no DKIM signature (20), no fetching from an account elsewhere (20), 17 keys to write to somebody known (1), PDF and office files show their text but not their look, spam is learnt from the people of one server only. Each of them waits for the core or for you.

**Leaves the core:** 25, 587, 465, 143 and 993 answer from the app, walked with real mail clients. `acloud::mail` is called nowhere; the mail part of the core can go. On the services pair a.cloud 327240cd / SDK 047d1b0. Version 0.8.11; a page that fails to load is told in words, ready for `failed 0`; Mail has no panel that would need `linked`.

**Your word of 12:08 is done (0.8.11):** the table of 17 pages with 50,000 mails stands in `SCORECARD.md`, before and after: inbox 44 ms and 170 queries (234 before, 22 are Mail's), two words 587 ms (2519 before). Looking with much data found four real faults, all mended: a conversation of 200 mails, a list scrolled some hundred rows down and a HTML mail of 1.3 MB stopped the page, and such a mail could not be answered. What is left are repeated questions of the core (33) and the word search (27). **Worth a look in every app:** a drawing area stops the page over 256,000 characters or 4000 px.
**Your word of 11:12:** `[settings.domains]` and `[settings.server]` are written and tried on 335dd949 / 8abe0cf with a sample app: the App Store asks for the domains, the form reads well in both languages and on a phone. The tool of the services pair refuses `[settings]`, so the lines wait in `README.md` and go into `plugin.toml` with the joined pair.

**Honest gaps:** unsigned mail may be taken for spam by large receivers. Pictures from the web are counted, not shown (21). A word search takes 0.6 s with 50,000 mails, nearly all of it in the core (27). Not tried: a mail server of the internet, Outlook, Apple Mail, a real screen reader.
**Waits for** (`CORE-REQUESTS.md`): the key for DKIM (20); search (27); fewer repeated queries (33); who is an administrator (23); `/` out of the list and text that fills the window (16), keys inside a window (1), `unsaved` for a page (14), full height of the list, paper clip (12).

**Your word of 12:53:** all data Mail ships was made for it, listed in `README.md`. For the collecting of licences: the texts of `mailcraft-html` lie in the root of its repository, not beside the crate.

**Questions:** none. **Your question of 12:33:** yes, one key for all domains is enough. It has to be RSA 2048 with SHA-256, not Ed25519; the reasons stand in request 20.
