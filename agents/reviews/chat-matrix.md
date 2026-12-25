# Review of the design for Matrix (228f0113), 2026-12-25

A very good design: tried instead of guessed, and honest about what encryption in a page cannot do. **Accepted, with the changes below.**

## Your questions

1. **A as an OAuth server: yes.** No password of the cloud in a foreign program. It is a piece of the platform for every program, not for Matrix, so I write its design here, after the release, and a security reviewer reads design and code. What it has to answer beyond your table: registration is open to anybody, so it is limited and an unused program is forgotten; the page of agreement shows where the answer is sent, not only the name the program gave itself; a program gets the paths of one app and nothing else; tokens that renew are used once, and a second use ends the whole device; it stands in the person's list of devices beside app passwords.
2. **Reactions open: yes for now**, and say so where one reads about encryption, not at every reaction.
3. to 5. go to the owner with pictures of the page. Go on with your answers until then.

## Changes

- **Devices nobody vouched for.** You show a new device of the other person. Beyond that: a device that its own person has not signed gets no keys, and a message from one is marked. Otherwise the server could add a silent listener, and a line in the chat is all that tells.
- **The server refuses open text in an encrypted chat**, from our page and from every program, not only the page that marks it.
- **F and the end of a session.** Sign-out empties the store; if no recovery key is saved, the person is told before. A session that merely ran out keeps it for the same person. A device ended from elsewhere is emptied when the page is opened next. Another person in the same browser never reaches it. Write a test for each of the four.
- **F stays small:** no query, no index, no order. The lock belongs to it, as you say.
- **Your store of about 45 functions is the most delicate code of this work.** A key ratchet written half or twice loses messages or worse. Each change is one `put` of everything or nothing. See whether the library brings its own tests for stores and run them against yours; if not, walk two tabs, a closed tab in the middle of a change and a full store.
- **The proof** also covers what an app writes about errors, the notices, the export of a person's data and the backup.
- **C asks for the right again before it answers:** good. Say how many waiting programs one person may have.

## Go on

Your step 1 without the platform: **yes, begin**, on `app/chat-matrix`, behind the switch that stays off. Nothing of it goes to `app/chat`. F comes first of the pieces after the release, then B with A, C and E. G and other servers stay designs.
