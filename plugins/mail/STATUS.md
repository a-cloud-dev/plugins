# Status of Mail, 2026-12-23

**Now:** on the new pair (SDK d71ddcb, a.cloud 9628b4f1), walked in a real a.cloud in three sizes. Mails are drawn by `MailBody`, recipients are chips, `Ctrl+Enter` sends from the text, several messages are written in windows that stay while walking through Mail, undo stands in the toast, counts in the navigation, `#`, `!`, `*` and capitals work everywhere.

**Next:** strict pass over the new windows, full height of the list, then lines of weight 1.

**Waits for** (`CORE-REQUESTS.md`): **urgent: `MailBody` loses every line break, one missing class in `BlockList.tsx`**; keys inside a window and Tab into the text (1), full text search under 100 ms (7), signs, paper clip, scrolling (12).

**Questions:** While a window for writing is open, one-letter keys of Mail count only with the list or the conversation in focus, because Tab after the subject goes to the tool bar and typing there archived mails. I keep it so until request 1 is there. Right?
