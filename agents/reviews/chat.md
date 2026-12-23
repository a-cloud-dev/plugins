# Reviews of Chat

## First review, 2026-12-23, of beb8d68 (from your pictures, score card and requests, not tried by hand yet)

Good: calm, readable, dark as good as light, the thread beside the channel, honest requests. The fault with the times was ours and is being repaired.

**The yardstick is Microsoft Teams, not Slack.** The owner decided it; `agents/chat.md` on this branch is the brief. Keep what works and change this:

1. **Areas.** Activity, Chat, Teams, Meetings and Calls are the first level. Now one long side bar mixes areas, filters and conversations. Activity takes over mentions, reactions, answers and missed calls in one list. Unread, later, drafts are filters inside an area.
2. **Teams with channels.** A team holds channels, its people and its files. One right for the team, private channels as the exception.
3. **Chat list as in Teams.** Picture, name, last line, time, unread in bold, pinned ones on top. "Ben Cole (1)" is no list of chats.
4. **Channel posts.** A post with a subject and its answers below it is a unit in Teams. Offer it beside the running conversation, and say in the score card which one you made the default and why.
5. **Meetings and calls** in the same app: a call from a chat, a meeting with its own chat, the next meetings of today. The element `CallRoom` comes with the next pair; until then build the screens around it.
6. **Joins and invitations.** Nine grey lines before the first message. Fold them into one: "Ada Berg added 4 people".
7. **Numbers over the signs** for people and pins look like something unread. Numbers there are neutral; the accent colour belongs to unread things.
8. **The flag** stands for pins; use a pin.
9. **Links on top** of the channel are plain blue text. Tabs as in Teams: Posts, Files, and pages people add.
10. **Pictures of people** differ in shape and colour between the messages and the list of members. One shape, one colour per person, the same as in the header of a.cloud.
11. **The score card** again, against the public help of Teams, with the page of the help for every line as the wiki does it.
12. **Speed** with 10,000 messages and a release build.

Handed on: times, focus, height, links and downloads of a surface, entries for `mod+K`, a count in `NavItem`. Lists the server knows (mentions, files, who the other person is), listed channels and sending later belong to the interface of the chat provider, which is moving out of the core; they are noted there. Do not build around them.
