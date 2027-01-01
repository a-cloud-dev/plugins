# Documents: together (10), design

For the lead, before anything is built. Written 2027-01-01. Nothing of this exists yet. Decisions I need from you are at the end, each with what I would do.

## What people want

Ada and Ben both see the folder "Household". Today each has a list of their own: Ada has sorted 300 documents, Ben sees the same 300 files without sender, kind and tags. They want to sort once, for both.

## The idea in short

- Somebody switches on **"Sort together"** for a folder. Whoever sees the folder can **join**. Nobody is joined without a press.
- From then on sender, kind, tags, day, amount, number and "checked" are **one thing per document** for those who joined.
- **Files alone decides who sees what.** Joining gives no right to any file. Who cannot see a file gets nothing of it, not even the name of a tag that is only used there.
- Everybody can leave and keeps a copy of how things are sorted.

Hidden until switched on, and only offered for folders in which the app already knows of somebody else. A person alone never sees it.

## On the screen

In the menu of a folder in the side bar: "Sort together ...". Then one question:

> **Sort "Household" together?**
> Whoever sees this folder and joins uses the same sender, kind, tags, day, amount and number, and can change them. Your notes and deadlines stay yours.
> 300 documents have your details. **[Share them]** [Start empty] [Cancel]

Ben opens the folder and sees one line above the list, which he can close for good:

> Ada sorts this folder together with others. **[Join]** [Not now]

If Ben has sorted something himself, joining asks once more, with the number: "12 documents have details of yours that are missing here. **[Add them]** [Keep them to myself]". Where both have a value, the shared one counts and Ben's goes into his history, from where he can take it over.

Afterwards: a small sign at the folder, and the history says "Ben, sender: Lindenau -> Finanzamt Lindenau". The folder menu shows who joined, and "Leave".

## What is shared and what is not

| | |
|---|---|
| **Shared** | sender, kind, tags, day, amount with currency, number, checked or not, history of these |
| **Each their own** | notes, deadlines, taken out, set aside, archive number, views, colours and order of tags, rules, inbox folder, proposals |
| **Later, if wanted** | a note or a deadline "for all who joined"; own fields of the same name and sort |

Why so: a note may be private and was written as private. Proposals are made from a person's other documents, so another person must not see them: **only what somebody set or confirmed is shared.**

## How it is stored

**The shared row holds names, not numbers of labels.**

- `common`: one per folder that is sorted together (the folder, since when).
- `member`: who joined which `common`.
- `reached`: which folders lie inside, kept up to date by the walk that exists.
- `shared`: one per `common` and file: day, sender, kind, tags, amount, currency, number as names and values, what of it was set, a counter for changes.

Each person keeps their own `document` row and their own labels, as now. The shared row is the truth; the worker copies it into the row of each member, using the member's own label of that name and making it if it is missing.

What speaks for it:

- **No leak by the list of labels.** There is no common list. A name exists only on a document, so whoever cannot see the document cannot meet it: not in suggestions, not as "exists already", not in counts.
- **Search, filters, rules, table, download, programs and assistants stay as they are**: they read the person's own rows.
- **One filter over everything.** "Lindenau" finds Ben's private and the shared documents, because it is one label of his.
- **Leaving is simple:** the copy is already there.
- Every change by hand, rule, program or assistant already passes one place, the history (`history::noting`). Sharing hooks in there.

What it costs: a change is written once per member, and the others see it some seconds later.

**Other ways I looked at**

| | why not |
|---|---|
| One set of labels that belongs to the folder | Renaming or "exists already" tells of documents one cannot see; every query has to look in two places |
| Details belong to the file, for all who see it, without joining | What Ada noted for herself would show as soon as she shares a file |
| One person's list, lent to others (as owner and guests) | Ends when that person goes; in a household nobody is "the owner" |

## Rules it follows

1. **Before copying to Ben the worker asks `files::still(Some(Ben), ...)`.** A "no" or no answer: nothing is written, and it is tried again once he sees the file.
2. **Who may change** the shared details: whoever joined and may change the file (`Entry::writable`). Who may only read the file sees them and cannot change them.
3. **Two at once:** only the fields somebody really changed are written. The same field twice: the later one counts, the history shows both. Undo only takes back a field that is still as one left it.
4. **Rules** of a person may fill an empty shared field and add tags, never replace or remove what is there. A change that came from somebody else can remind or tell the person, but never starts a rule that changes shared fields. So two rules cannot chase each other.
5. **Renaming a label** is asked for documents sorted together: "also for the others in 40 documents?" It changes only documents this person sees and may change. Merging and deleting work the same way. A name somebody else gave is not changed in the background.
6. **Labels that came by copying** go away again when the person sees no document with them any more, unless they used them themselves.
7. **Nested folders:** the nearest folder above the file that is sorted together counts. Ben may see only "Household / Tax": he can join there. He is never told the name of the folder above or that there is more.
8. **A file moved out** of the folder: whoever still sees it keeps the details as their own. **Moved in:** it starts without shared details; the person who has some is offered to add them.
9. **Folder closed or share taken back:** hidden at once as today, kept for the same time, nothing newer is copied meanwhile. When it comes back, the newest state is copied.
10. **Removed person:** their rows go, the shared details stay for the others, the history says "somebody". When the last one leaves, `common` and everything below it goes.
11. **No message** is sent when somebody starts, joins or changes something.
12. Nobody can switch it off for others. Each can only leave.

**Learning:** proposals learn from a person's own rows that are confirmed and visible to them. With copies these include what others confirmed. That is a person learning from documents they see, so the rule "learned knowledge never shows words of documents to another" holds. When access ends, what was learned from there ends in the same moment, as today.

## Tests before code

Against a real PostgreSQL, with three people: Ada and Ben in the folder, Cem sees one file of it only.

- Cem joins for his file and learns no other sender, kind, tag, count, number of documents, folder name or proposal.
- A tag used only on a document Ben cannot see: not in his list, suggestions, search, programs or history; adding a tag of the same name tells him nothing.
- Right taken back between change and copy: nothing is written for Ben.
- A note, a deadline, a proposal and an unconfirmed value of Ada never reach Ben, also not when she starts sharing.
- Without joining nothing changes for Ben, and nothing of his reaches Ada.
- Only reading: refused on the page, for programs and for assistants.
- Two changes at once, undo after a change by another, two rules against each other.
- Join, leave, join again; moved out, moved in; nested folder; folder closed and opened; person removed; last one leaves.
- A worker stopped in the middle goes on, and nothing is copied twice.

## What I do not know yet

- **How fast** 1,000 documents for 5 people are copied. To be measured in the real cloud before the page is built.
- **Changing many at once:** `Entry::writable` is asked file by file today. Whether that holds for some hundred chosen documents has to be measured.
- **Room:** 366,317 bytes of the server part are left. I cannot say yet how much this takes, nor what `main` takes when it is merged.
- Whether `files::still(Some(person), ...)` is meant to be asked for another person inside a request. The design does not need it, the worker asks.
- All people of a large group: meant for a household or a small office. I would stop at 50 members per folder.

## Order of building

Each step usable and pushed by itself, after points 1 to 5 of your reading of `672dc9cf`.

1. Tables, copying, rights and all tests about privacy, without a page.
2. Starting, joining, leaving, the history with names. Measured in the real cloud with two accounts.
3. Renaming for others, rules, files moved in and out, programs.
4. Only if you want it: notes and deadlines for all.

## Please decide

| | Question | I would |
|---|---|---|
| A | Joining by a press of each person, or for all who see the folder at once? | By a press |
| B | Who may start? | Whoever may change the folder |
| C | May people who can only read change the details? | No |
| D | Is "checked" shared? | Yes: one person checks, for all |
| E | Notes and deadlines for all: now or later? | Later, and always chosen one by one |
| F | Archive number: one for the household, as there is one shelf of paper? | Later; each their own until then |
| G | May the details stay when the person who started is removed? | Yes, for those who joined |
| H | Is a delay of some seconds for the others fine? | Yes |
