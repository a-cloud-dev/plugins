import { useVisit } from '@a-cloud/ui'
import type { Frame } from '../generated.ts'
import { neighbour, pathOf } from './rooms.ts'

export type Opened = 'jump' | 'channel' | 'status' | 'keys' | 'shelf' | number | null

export function useDoes(frame: Frame, room: string | undefined, open: (what: Opened) => void): Record<string, () => void> {
  const visit = useVisit()
  const go = (path: string) => () => void visit('get', path)
  const step = (way: 1 | -1, onlyUnread: boolean) => () => {
    const next = neighbour(frame, room, way, onlyUnread)
    if (next) void visit('get', pathOf(next.id))
  }
  return {
    jump: () => open('jump'),
    status: () => open('status'),
    shortcuts: () => open('keys'),
    search: go('/search'),
    message: go('/people'),
    unreads: go('/unreads'),
    threads: go('/threads'),
    activity: go('/activity'),
    later: go('/later'),
    channels: go('/channels'),
    next: step(1, false),
    previous: step(-1, false),
    nextUnread: step(1, true),
    previousUnread: step(-1, true),
  }
}

export const PAGE_KEYS: [string, string, string][] = [
  ['k', 'jump', 'keys.jump'],
  ['/', 'search', 'nav.search'],
  ['c', 'message', 'message.new'],
  ['?', 'shortcuts', 'keys.title'],
  ['n', 'nextUnread', 'keys.nextUnread'],
  ['j', 'next', 'keys.next'],
  ['h', 'previous', 'keys.previous'],
  ['y', 'status', 'status.set'],
  ['g u', 'unreads', 'nav.unreads'],
  ['g t', 'threads', 'nav.threads'],
  ['g a', 'activity', 'nav.activity'],
  ['g l', 'later', 'nav.later'],
  ['g c', 'channels', 'nav.browse'],
]
