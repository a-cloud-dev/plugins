# Status of Mail, 2026-12-25

**Leaves the core:** 25, 587, 465, 143 and 993 answer from the app, walked with real mail clients. `acloud::mail` is called nowhere; the mail part of the core can go. On the services pair a.cloud 5f1b2d60 / SDK 7577993.

**Now:** forged senders are recognised (SPF, DKIM, DMARC) and land in spam with a warning. An import takes files of any size and goes on after a break (115 MB, 10,000 messages). Files show in the list and open with one click. A search opens the message that holds the words and marks them in it. `reached_at` (01:22) is called since ea500721. **Mail, Contacts (a1378639) and Calendar (88fd3b95) walked on one server:** an invitation to an address only Mail knows is answered and stands in the calendar (`reached_at`, Calendar 1.5.0).

**Next:** the connection for delivery is written (`src/abroad/net.rs`, `gate::deliver`) and was tried against servers of the test through a port made for that only: encrypted handover, next server after a silent one, unknown domain, domain without mail. It needs the worker to call `deliver`, `[connects.delivery]` and one constant. Until it comes (23:48) the walk as a person from Gmail and the open lines of the score card, then DKIM for what leaves.

**Set the domain** in the settings of the app (`domains`, example `example.org`); everybody gets an address of their name at the first visit. `[lookups]` is new in `plugin.toml`.

**Honest gaps:** mail to other servers is named as not delivered until a worker can start it. Pictures from the web are counted, not shown (21). A word search takes over a second with many mails, nearly all of it in the core (27).

**Waits for** (`CORE-REQUESTS.md`): the worker without a port (20) and the key for DKIM; search (27); who is an administrator (23); `/` out of the list and text that fills the window (16), keys inside a window (1), `unsaved` for a page (14), full height of the list, paper clip (12).

**Questions:** none.
