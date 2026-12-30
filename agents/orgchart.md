# Org chart: the order

Read `agents/new-app.md` first. Folder `plugins/orgchart`, branch `app/orgchart`, working name "Org chart" / "Organigramm" (in one place). Examples to read: `plugins/contacts`, `plugins/projects`. Measured against the org charts of Microsoft Teams/Delve, Personio and Pingboard. A SMALL app: good and quick rather than large.

What it is for: everybody in a company sees who does what, in which department, and who leads whom. The cloud knows only names, addresses and groups of people; title, department and lead are kept by this app.

1. **See it:** a tree from the top or around one person; open and close branches, zoom, move with mouse, touch and keys; quick with 5,000 people (only what is in sight is drawn). A person's card: picture, title, department, place, lead, team, address, phone if given. Search by name, title, department. On the phone a list to walk up and down through, not a shrunken drawing. Second view: departments; third: a plain list to sort and filter. A screen reader gets a real tree.
2. **Keep it:** people of the cloud are chosen, people without an account may be added too; title, department, place, lead, second lead (dotted line), deputy, start day; open positions and who fills them; several people in one position. Drag to another lead, with undo; circles are impossible. A change can carry a day ("from 1 March") and shows up by itself then. History: who changed what.
3. **Who may:** everybody in the company sees it at first, an administrator can narrow this; a few named people edit, or the lead of a department only their part. Every person may correct their own phone and place if this is allowed. Fields can be shown only to editors. No birthdays, pay or private data: it is not a personnel file.
4. **In and out:** import from CSV and Excel with a preview and what will change, matched by address, repeatable; export as CSV, picture and PDF (A4/A3, over several pages if needed), saved into Files at a place that is remembered. Printing.
5. **For the suite:** other apps can ask "title, department, lead, deputy and team of this person" through the platform's calls between apps, with the rights of whoever looks (Contacts, Chat, later requests for leave). Results in the search of the cloud. Tools for assistants, read only: who leads X, who is in department Y.

Keep in mind: a person whose account is gone leaves an open position; their team does not vanish. Several companies or trees in one cloud are possible.
Step 1 and 2 are done when a company of 60 made-up people is imported, changed by dragging and found by title, on 1440 and 390 px, and 5,000 people stay quick (say how you measured).

## Title and department belong to the profile (the owner's wish)

A title must stand in the profile of a person and be the same everywhere: account page, people picker, Contacts, Chat, org chart. So there is ONE place for it: **title and department of people with an account live in the profile, in the core**; this app shows them and, where an administrator has allowed it, changes them there. Lead, deputy, positions and the tree stay in this app.
The core does not have this yet; the lead builds it (read with the names of people; write only for apps an administrator allowed; settable by administrators, by import and by single sign-on). Put reading and writing of both behind one part in the app and keep them in a table of your own until the core has it, with one step that moves them over. People without an account and open positions keep theirs in the app.

## 2026-12-30, noon: the design is accepted (c841f70b)

- **Who is an administrator:** no app is told yet. Use the way of Mail (`plugins/mail` on main, the one function around `directory::members`), in ONE function, checked by every route on the server.
- **"Visible to everyone" means people of the cloud, not guests.** Guests see a chart only when it is shared with them. A test with a guest.
- **One position per person:** keep it, but say it in words when an import or a dragging would give somebody a second one, and offer "second lead" there.
- **Undo** must never overwrite what somebody else changed since: then say so and offer the newest state.
- **Pictures of people** are noted for the core. Initials until then.
- "Forms", "Whiteboard" and you are built at the same time. A missing part of the kit goes into your status file, not into the app.
- **Coming later, leave room for it (the owner's wish):** departments, teams of a lead, positions and roles ("First aid", "May order") shall be usable as groups for rights in the whole cloud, also in a company's own apps. The core will get a general way for an app to keep groups. Until then: roles as a small list on a position, one place in the code that says who belongs to a department, a team, a position or a role at this moment, and the call between apps "who leads this person, who stands in". Give no rights yourself and make no groups.
