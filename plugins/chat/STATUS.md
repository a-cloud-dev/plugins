**leaves the core: step 1 stands** (`src/messenger.rs` is the only access to rooms and messages, `src/datebook.rs` to dates). Step 2, own tables, is being built.

# Status of chat

**Now:** 2026-12-24, on the third pair (SDK ee75d9e, a.cloud 73fdd82f). Rooms, members, messages, reactions, read marks, search and files move into tables of our own behind `src/messenger.rs`; the app above it stays as it is. Meetings are planned, changed and called off in the calendar app (`fe5f490`), run with two people.

**Next:** calls between two and in groups on our own tables, then the paths for Matrix programs. Then the score card again.

**Waits for:** `#[acloud::serve]` in a pair, the entry to the media server (CR 15), sending later (CR 7). Without a calendar app our page "Calendar" answers 403 until CR 30 is mended.

**Questions:** the branch `lead/calendar-storage` is not on the server of this repo. Is it to be read elsewhere? Until then I take my own way: one counter for all changes, taken as the last step of a write, so its numbers appear in the order of commits.
