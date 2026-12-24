# Status of Mail, 2026-12-24

**Leaves the core:** step 4 stands, 25, 587, 465, 143 and 993 answer from the app, walked with real mail clients (20 MB both ways, IDLE at once). `acloud::mail` is called nowhere. The mail part of the core can go; sending to other servers is still missing (20). Pair of 15:16: a.cloud 05876c23 / SDK 7a8ac1f, the badge works.

**Now:** Contacts hears whom one writes to and what known people write (15:27), walked with Contacts 8de916f9. An invitation is answered with `respond_to` of Calendar bb0bc5af, tested, not walked: `/remote.php/dav/…` is still held by the core of this pair and Calendar cannot be installed on it. Sending to other servers is written against small traits of my own (`src/abroad`, `src/office/errands.rs`): MX in order, encryption, dots, retries for five days, a returned letter in plain words, 2,000 people a day. It opens with one constant once `connect` and `dns::mx` are there. **Next:** DKIM for what leaves, then the open lines of the score card.

**Set the domain** in the settings of the app (`domains`, example `example.org`); everybody gets an address of their name at the first visit. Install Contacts and Calendar first, then Mail (request 29).

**Honest gaps:** mail to other servers is named as not delivered. Pictures from the web are counted, not shown (21). A word search takes over a second with many mails, nearly all of it in the core (27).

**Waits for** (`CORE-REQUESTS.md`): the way out (20), also **TXT answers of the name server**, without which a forged sender cannot be told from a real one; optional apps that are not there or old (29); search (27); who is an administrator (23); `/` out of the list and text that fills the window (16), keys inside a window (1), `unsaved` for a page (14), full height of the list, paper clip (12).

**Questions:** where does the private key for DKIM live? `[signing]` only signs web tokens. Mine until you say otherwise: in a table of the app, never shown, never in an export. Better would be `secrets::sign(name, bytes)` with RSA and SHA-256.
