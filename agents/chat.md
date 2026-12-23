# Chat and meetings, one app

Decision of the owner, 2026-12-23: chat and meet are **one** app and follow **Microsoft Teams**. The scorecard compares with Teams, by its public documentation (support.microsoft.com). What is built already stays: conversations, threads, search, reminders and the drawing of messages are needed in Teams as well. Change the order of the screens, not the engine below.

## How the app is laid out

The rail of Teams is our side navigation; the frame of the cloud (head line, search, bell) stays.

1. **Activity**: mentions, answers, reactions and missed calls in one list, with a filter for unread.
2. **Chat**: the list of conversations with pinned ones on top, last message, time, unread; beside it the conversation with the tabs Chat, Files and Details, and the buttons for video call, call and adding people at the top right.
3. **Teams and channels**: teams as groups with their channels below. In a channel posts have a subject line and answers below them; the conversation of a thread opens at the side.
4. **Meetings**: today and the coming days, "Meet now", "Join with a link", planning a meeting. The planning itself writes into the calendar of the person.
5. **Calls**: history, missed calls, call back, people one calls often.

## Meetings and calls

- Before joining: preview of the camera, microphone, devices, name of the meeting.
- In the call: gallery and speaker view, share the screen, raise a hand, reactions, the list of people, the chat of the meeting at the side, a small window while the person goes on working.
- After it: the chat of the meeting stays as a conversation with the same people.
- The picture and sound are drawn by the element `CallRoom` of the next SDK (0.52). Until it is out, build everything around it: the meetings screen, the call buttons, history, the page `/call/{room}` with a place for the element. Never `acloud::calls` tickets.
- What `CallRoom` lacks compared with Teams goes into `CORE-REQUESTS.md`, most costly first: raising a hand, background blur, waiting room, recording, live captions, breakout rooms, dial-in. Say which of them people use every day.

## Order

1. Chat between two and in groups, as fast and complete as Teams: composing with format bar, mentions, files, pictures, reactions, answers with quote, edit, delete, read marks, search inside.
2. Navigation and the five areas above.
3. Teams and channels.
4. Meetings and calls.
5. Presence and status message ("Available, Busy, Do not disturb, Away"). The platform has no presence yet; put it into the requests.

Name and logo are our own. No name, sign or picture of Microsoft in the app.
