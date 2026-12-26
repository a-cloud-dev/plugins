import type { Page } from '@a-cloud/ui'
import type { Frame } from '../generated.ts'
import { offsetNow } from './clock.ts'
import { isChannel, newest, pathOf, titleOf } from './rooms.ts'

export type Finding = { placeholder: string; value: string; onSearch: (text: string) => void; onType?: (text: string) => void }
type Told = Required<Pick<Parameters<typeof Page>[0], 'search'>>['search']

const MOST_ROOMS = 280
const MOST_LETTERS = 150
const ROOM = 'room:'

const THINGS = [
  { id: 'message', text: 'message.new', icon: 'edit', keys: 'n' },
  { id: 'meeting', text: 'meeting.new', icon: 'calendar' },
  { id: 'channel', text: 'channel.new', icon: 'plus' },
  { id: 'channels', text: 'nav.browse', icon: 'comment' },
  { id: 'later', text: 'nav.later', icon: 'bookmark' },
  { id: 'status', text: 'status.set', icon: 'user' },
] as const

type Shown = NonNullable<Told['commands']>[number]

const iconOf = (kind: string): Shown['icon'] => (kind === 'meeting' ? 'calendar' : kind === 'direct' ? 'user' : kind === 'group' ? 'people' : 'comment')

export const searchPath = (query: string, after?: string): string => `/search?query=${encodeURIComponent(query)}&offset=${offsetNow()}${after === undefined ? '' : `&after=${encodeURIComponent(after)}`}`

export function toldSearch(frame: Frame, t: (key: string) => string, own?: Pick<Finding, 'placeholder' | 'value'>): Told {
  const all = newest(frame)
  const rooms = [...all.filter((room) => room.kind === 'direct'), ...all.filter((room) => room.kind !== 'direct')].slice(0, MOST_ROOMS)
  const teamOf = (id: number | null) => frame.teams.find((team) => team.id === id)?.name
  return {
    placeholder: own?.placeholder ?? t('search.label'),
    value: own?.value ?? '',
    commands: [
      ...rooms.map((room) => {
        const team = isChannel(room) ? teamOf(room.team) : undefined
        const name = titleOf(room, t('room.nameless')).slice(0, MOST_LETTERS)
        return { id: `${ROOM}${room.id}`, label: team ? `${name} · ${team.slice(0, 40)}` : name, icon: iconOf(room.kind) }
      }),
      ...THINGS.filter(({ id }) => frame.calendar || id !== 'meeting').map(({ text, ...thing }) => ({ ...thing, label: t(text) })),
    ],
  }
}

export const pathFound = (id: string): string | null => (id.startsWith(ROOM) ? pathOf(id.slice(ROOM.length)) : null)
