import { useVisit } from '@a-cloud/ui'
import { post, type Frame } from '../generated.ts'
import type { Act } from './act.ts'
import { neighbour, pathOf } from './rooms.ts'

export type Opened = 'jump' | 'channel' | 'team' | 'meeting' | 'status' | 'keys' | 'shelf' | { shelf: number } | { team: number } | { sorted: string } | { poll: string } | { folder: string } | null
export type Does = Record<string, (value?: string) => void>

export async function startCall(act: Act, room: string, audio: boolean): Promise<void> {
  await act.run(post(`/call/${room}/enter`), { audio })
  act.go(`/call/${room}${audio ? '?audio=true' : ''}`)
}

export function useDoes(frame: Frame, room: string | undefined, act: Act, open: (what: Opened) => void, done = ''): Does {
  const visit = useVisit()
  const go = (path: string) => () => void visit('get', path)
  const step = (way: 1 | -1, onlyUnread: boolean) => () => {
    const next = neighbour(frame, room, way, onlyUnread)
    if (next) void visit('get', pathOf(next.id))
  }
  const answer = (audio: boolean) => () => {
    if (frame.ringing) void startCall(act, frame.ringing.room, audio)
  }
  return {
    jump: () => open('jump'),
    status: () => open('status'),
    shortcuts: () => open('keys'),
    channel: () => open('channel'),
    channelIn: (team) => open({ team: Number(team) }),
    team: () => open('team'),
    shelf: (shelf) => open(shelf === undefined ? 'shelf' : { shelf: Number(shelf) }),
    shelfWith: (room) => open(room === undefined ? 'shelf' : { sorted: room }),
    meeting: () => open('meeting'),
    poll: () => (room === undefined ? undefined : open({ poll: room })),
    folder: (folder) => (room === undefined ? undefined : open({ folder: folder ?? '' })),
    acceptVideo: answer(false),
    acceptAudio: answer(true),
    decline: () => {
      if (frame.ringing) void act.run(post(`/call/${frame.ringing.room}/decline`))
    },
    readAll: () => void act.run(post('/seen/all'), {}, done),
    search: go('/search'),
    message: go('/people'),
    activity: go('/activity'),
    chat: go('/'),
    teams: go('/teams'),
    meetings: go('/meetings'),
    calls: go('/calls'),
    later: go('/later'),
    channels: go('/channels'),
    next: step(1, false),
    previous: step(-1, false),
    nextUnread: step(1, true),
    previousUnread: step(-1, true),
  }
}

export const PAGE_KEYS: [string, string, string][] = [
  ['g', 'jump', 'keys.jump'],
  ['n', 'message', 'message.new'],
  ['?', 'shortcuts', 'keys.title'],
  ['1', 'activity', 'nav.activity'],
  ['2', 'chat', 'nav.chat'],
  ['3', 'teams', 'nav.teams'],
  ['4', 'meetings', 'nav.meetings'],
  ['5', 'calls', 'nav.calls'],
]
