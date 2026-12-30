import type { Frame, RoomLine } from '../generated.ts'
import { plainOf } from './plain.ts'
import { isChannel, isOwn, sections } from './rooms.ts'
import { statusText } from './status.ts'

export type RailRow = { id: string; muted: boolean; name: string; kind: string; words: string; at: string | null; unread: number; loud: boolean; starred: boolean; draft: boolean; locked: boolean; invited: boolean; mates?: string[]; presence?: string; shelf: number | null; level: string; hidden?: true }
export type RailGroup = { id: string; title: string; team: number | null; owner: boolean; rows: RailRow[]; away: RailRow[]; shut?: true }
export type Own = { name: string; presence: string; words: string; due: number }
export type Rail = { area: 'chat' | 'teams'; groups: RailGroup[]; shelves: { id: number; name: string }[]; more: boolean; own: Own }

const WITH_WORDS = 200

export const areaOf = (room: Pick<RoomLine, 'kind'>): Rail['area'] => (isChannel(room) ? 'teams' : 'chat')

const saidIn = (room: RoomLine, me: string, you: string, file: string): string => {
  if (room.said === '' && !room.carries) return room.topic.slice(0, 90)
  if (room.draft) return plainOf(room.said).slice(0, 90)
  return `${room.by === me ? you : (room.by.split(' ')[0] ?? room.by)}: ${plainOf(room.said).slice(0, 90) || file}`
}

const rowOf = (room: RoomLine, me: string, you: string, file = ''): RailRow => ({
  id: room.id,
  name: isOwn(room, me) ? `${room.name.slice(0, 90)} (${you.toLowerCase()})` : room.name.slice(0, 90),
  kind: room.kind,
  words: isChannel(room) ? '' : saidIn(room, me, you, file),
  at: room.at,
  unread: room.unread,
  loud: room.mentions > 0,
  starred: room.starred,
  muted: room.muted,
  draft: room.draft,
  locked: room.encrypted || (isChannel(room) && !room.listed),
  invited: room.invited,
  ...(room.kind === 'group' && { mates: room.mates.map((mate) => mate.name.slice(0, 60)) }),
  ...(room.kind === 'direct' && { presence: room.mates[0]?.presence }),
  shelf: room.shelf,
  level: room.unread > 0 ? room.level : '',
  ...(room.hidden && { hidden: true as const }),
})

export const ownOf = ({ name, status, due }: Frame): Own => ({ name, presence: status.presence || 'available', words: statusText(status), due })

export function railOf(frame: Frame, area: Rail['area'], you: string, current?: string, file = ''): Rail {
  let before = 0
  const groups = sections(frame, area, current).map((shown) => {
    const rows = shown.rooms.map((room, at) => (before + at < WITH_WORDS ? rowOf(room, frame.name, you, file) : { ...rowOf(room, frame.name, you), words: '' }))
    before += rows.length
    const team = frame.teams.find((one) => shown.id === `team:${one.id}`)
    return { id: shown.id, title: shown.title, team: team?.id ?? null, owner: team?.owner ?? false, rows, away: (shown.away ?? []).map((room) => rowOf(room, frame.name, you, file)), ...(team?.shut && { shut: true as const }) }
  })
  return { area, groups, shelves: frame.shelves, more: frame.more_rooms, own: ownOf(frame) }
}
