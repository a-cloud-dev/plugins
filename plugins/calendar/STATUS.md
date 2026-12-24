# Status

**Now:** on the pair a.cloud 805397b1 / SDK 4413667 (0.87.0). The calendar reads no mail any more. Without the mail app: invitations leave as before, answers go to the confirmed address of the person, and the file of an answer (`.ics`) is imported and then enters it. Guests invited before are suggested by the calendar itself. New: another time that a guest proposes in another program is read. A guest can now answer a single date of a series, on every way. All tests green; walked in the browser with two people and without a mail app.

**For Mail:** call `arrived(text, from)` of `dates` 1.4.0 for every mail with a `text/calendar` part, From as it was received. It enters answers, proposals, changes and cancelling, and says whether anything changed; calling it again does no harm. Answer an invitation with `respond_to(text, from, answer)`. Until Mail calls `arrived`, answers do not come in by themselves.

**For the lead:** `app/calendar-functions` is contained in `app/calendar` and can go.

**Next:** the open lines of the score card. Suggestions from Contacts with 0.90.0, because today a missing optional app ends the page.

**Waits for:** 0.90.0, `directory::members(group)`, `acloud::caller()`, and Mail calling `arrived`.

**Questions:** none. The secret of invitations is not tried between two real servers yet.
