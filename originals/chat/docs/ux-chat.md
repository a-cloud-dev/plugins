# Chat UX

| Page or flow | User goal | Path | Expected behavior |
| --- | --- | --- | --- |
| Room list | Find a conversation | /chat | Show direct messages, groups and invitations; identify encrypted rooms. |
| New conversation | Understand privacy before starting | /chat → New chat | Choose encryption for use in a Matrix app. The dialog explains which conversations the server can read. |
| Room | Understand message privacy | /chat/{room} | Show the encryption status with an accessible label. |
| Encrypted room | Find a usable client | /chat/{room} | Explain that browser chat cannot decrypt messages and direct the user to a Matrix client. |
| Room settings | Review participants and settings | /chat/{room} → Settings | Preserve existing permissions and actions. |
| Search and threads | Find prior messages | /chat/{room} → Search or thread | Preserve existing navigation and access restrictions. |

Web chat uses server-side Matrix events. The default keeps web messaging available. Selecting encryption requests Matrix encryption at creation. Direct chats are reused only when their encryption state matches. Group policy may require or prohibit encryption. The browser has no Olm or Megolm implementation, so encrypted rooms cannot be read or written here. Matrix clients can provide end-to-end encryption. An encrypted room cannot be downgraded.
