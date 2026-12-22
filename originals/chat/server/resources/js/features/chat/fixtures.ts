import type { ChatMember, ChatMessage, ChatReaction } from '@/types/api'

let counter = 1

export function messageOf(overrides: Partial<ChatMessage> = {}): ChatMessage {
  const id = overrides.id ?? `$event${counter++}`
  return {
    id,
    sender: '@anna:example.test',
    senderName: 'Anna Weber',
    senderUsername: 'anna',
    at: 1_700_000_000_000,
    kind: 'text',
    body: 'Hello',
    own: false,
    edited: false,
    redacted: false,
    mentionsMe: false,
    encrypted: false,
    replyTo: null,
    threadRoot: null,
    threadReplies: 0,
    reactions: [],
    media: null,
    file: null,
    ...overrides,
  }
}

export function memberOf(name: string, username: string, overrides: Partial<ChatMember> = {}): ChatMember {
  return { userId: `@${username}:example.test`, username, name, membership: 'join', power: 0, role: 'member', ...overrides }
}

export function reactionOf(key: string, count: number, mine = false, names: string[] = []): ChatReaction {
  return { key, count, mine, names }
}
