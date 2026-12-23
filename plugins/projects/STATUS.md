# Status of Projects, 2026-12-23

**Now:** rules over several projects. Done today: rules of a.cloud with one test program, files from the Drive, files as tiles or list, keys switched off per person, five more gadgets.

**Next:** stage 5 without the network (development links, forms).

**Waits for** (since 2026-12-23, all in `CORE-REQUESTS.md`): empty column of a board, faces as filters, cells edited in place, members of a group for `membersOf`; ring and steps in `Chart`; links to the web; `Calendar`; `#[event]` without a comment; servers that an administrator adds (see 1).

**Questions**

1. Web requests in rules. Which addresses: only `https` servers an administrator of the cloud approved. Who allows: that administrator names the server, an administrator of the project picks from these in a rule, members cannot. Secrets: only in `acloud::secrets`, bound to one server, set once, never shown, not in the rule, its history or an export. Sent: key, summary, status and link of the issue, nothing of issues with a security level. But `[fetch] hosts` is fixed in `plugin.toml`, so no server of a customer can be named. My answer if nobody replies: I build nothing of it until hosts can be added by the administrator.
2. Webhooks from outside need an address without sign-in. My answer: they wait as well.
