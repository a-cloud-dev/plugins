import type { Frame, RoomHead, RoomLine } from '../generated.ts'
import { isChannel } from './rooms.ts'

export type Placed = { room: string; starred: boolean; notify: string; shelf: number | null; shelves: { id: number; name: string }[]; isChannel: boolean }
export type More = { id: string; label: string; checked?: boolean; apart?: boolean }
export type Doing = { path: `/c/${string}/place` | `/c/${string}/notify`; input: { starred?: boolean; shelf?: number | null; moved?: boolean; notify?: string }; done?: string }

type Say = (key: string) => string

const NOTIFY = ['everything', 'mentions', 'nothing'] as const

export const placedOf = (room: RoomLine, head: RoomHead, { shelves }: Frame): Placed => ({ room: room.id, starred: room.starred, notify: head.notify, shelf: room.shelf, shelves, isChannel: isChannel(room) })

export const starOf = ({ starred }: Placed, t: Say): More => ({ id: 'star', label: t(starred ? 'star.undo' : 'star.do') })

export const notifyOf = ({ notify }: Placed, t: Say): More[] => NOTIFY.map((id, index) => ({ id: `notify:${id}`, label: t(`notify.${id}`), checked: notify === id, apart: index === 0 }))

export const shelvesOf = ({ shelf, shelves, isChannel }: Placed, t: Say): More[] => [
  ...(isChannel ? [] : shelves.filter((one) => one.id !== shelf).map((one, index) => ({ id: `into:${one.id}`, label: `${t('shelf.into')} ${one.name}`, apart: index === 0 }))),
  ...(shelf === null ? [] : [{ id: 'out', label: t('shelf.out') }]),
]

export function doingOf(id: string, { room, starred }: Placed): Doing | null {
  if (id === 'star') return { path: `/c/${room}/place`, input: { starred: !starred } }
  if (id.startsWith('notify:')) return { path: `/c/${room}/notify`, input: { notify: id.slice(7) }, done: `notify.${id.slice(7)}` }
  if (id === 'out') return { path: `/c/${room}/place`, input: { shelf: null, moved: true } }
  if (id.startsWith('into:')) return { path: `/c/${room}/place`, input: { shelf: Number(id.slice(5)), moved: true } }
  return null
}

export function choicesOf({ shelf, shelves }: Placed, t: Say): { value: string; options: { value: string; label: string }[] } {
  return { value: shelf === null ? 'out' : `into:${shelf}`, options: [{ value: 'out', label: t('shelf.none') }, ...shelves.map((one) => ({ value: `into:${one.id}`, label: one.name }))] }
}
