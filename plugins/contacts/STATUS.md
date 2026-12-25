# Status of contacts

2026-12-25, 04:10 CET

**The round before the release is done, all six points.** Version 0.3.0 on a.cloud 4e3818f9 and SDK 711f257 (0.92.0), both unchanged. Numbers and proofs: `SCORECARD.md`, "The round before the release".

- **1 Worse lines:** blocking belongs to Mail. New: the birthday on the home page, see 2.
- **2 Browser, two people:** five faults mended. Open pages now follow what others do, about 260 ms; sharing by keyboard; a deleted or unshared contact says so instead of the bare error page; a begun note never goes over another one. Not mendable here: **the home page asks no app for its day** (CORE-REQUESTS 10), so no birthday shows, and for Calendar and Tasks no meeting and no task of today.
- **3 Fresh cloud:** every page says what to do; two entries that need a mail app come only when there is something in them.
- **4 Update:** nothing lost, open pages went on, with 80 and with 49,804 contacts. This version newly uses `platform/live`.
- **5 Speed, 49,804 contacts:** bin 386 to 40 ms, search of one letter 179 to 117. All under 200 ms but the slow end of merge suggestions (163/206), left as it is.
- **6 Code:** nothing dead left, one home-made field replaced by the one of the kit.
- **For Calendar:** `birthdays(from, to)` of Contacts is there and nobody calls it yet.
- **Next:** what the lead finds. **Waits for:** the slot for mails and meetings (5), details in the directory (6), the home page (10). **Questions:** none.
