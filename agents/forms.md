# Forms: the order

Read `agents/new-app.md` first. Folder `plugins/forms`, branch `app/forms`, working name "Forms" / "Formulare" (in one place). Measured against **Google Forms**, with what people miss there from Microsoft Forms and Typeform. Examples to read: `plugins/wiki` (editing, rights), `plugins/projects` (its forms, lists), `plugins/calendar`.

1. **Make a form as easily as in Google Forms:** a list of cards, the chosen one is edited in place, saved by itself. Questions: short and long text, one choice, several, drop-down, scale, stars, grid (one or several per row), date, time, number, address, file. Texts, pictures, sections as pages. Required, hints, checks (number between, length, pattern in plain words), "Other", mixed order. Move by dragging and by keys, copy, undo. Look: colour and picture on top. Preview. Templates (feedback, registration, order, request, quiz).
2. **Answer it:** one page or by sections, with progress; a draft survives a reload; confirmation text; change one's answer if allowed; one answer per person if wanted; open from/until, closed after N answers. Whether names are recorded is said clearly at the top; "without names" is really without names, also for the maker, administrators and in the audit as far as the app decides it. Very good on the phone.
3. **Answers:** live summary with charts (from the kit), by question, one by one; filter; export to Excel and CSV into Files, and a table that stays up to date if it can be done well; files of answers go into one folder in Files of the maker; delete answers; notice at a new answer (each, or once a day).
4. **Branches and more:** go to a section by the answer; show a question only if; quiz with points, right answers and feedback; answers taken over into later texts; values filled in by the link; limits per choice ("20 places", never oversold when two press at once).
5. **Together:** several people edit with the rights of the platform (view, edit, see answers apart); share by link inside the cloud, with people and groups; reminder to those who have not answered (only if names are recorded).
6. **Requests with approval:** a form can have a next step: named people say yes, no or ask back; the asker sees the state. Keep it small.
7. **For the suite:** results in the search of the cloud; assistants may read forms and summaries only as the person may, and never answer for somebody.

**People without an account:** wanted most by everybody, and the platform has no public pages yet. Do not build a way around it. Write in your status what a public form needs (address, limits, protection against machines without an outside service, files, data protection, language), and keep "who answers" as one part so that it comes in later without other changes.
Step 1 to 3 are done when a registration with 12 questions is made in a few minutes, answered by 200 made-up people, read as a summary and opened as a table, on 1440 and 390 px.

## 2026-12-30, noon: the design is accepted (0f3f3cf3)

- **Without names:** with few answers the day, the order, the number of an answer or a file can still give a person away. Numbers of such answers must not follow the order of arrival, names of uploaded files and who uploaded them must not be kept, the table in Files is written in a mixed order, and "3 of 5 have answered" beside a list of names is shown only from five answers on. A test for each. Reminders go to those who have not answered without telling the maker who that is.
- **Results as a table that stays up to date:** a cell beginning with `=`, `+`, `-` or `@` must stay text in Excel and CSV.
- **Changing a form that already has answers:** a question that is gone or changes its kind keeps its old answers, and the maker is told before.
- **People without an account** come with the public pages of the core; `src/visitor.rs` is the right place. Build nothing of your own for it.
- **Limits per choice and "closed after N":** counted in the same transaction as the answer; a test with two answers at the same moment.

- **2026-12-30:** the sign of the app is drawn, `agents/icons/forms.svg`, rule in `agents/COMMON.md`.
