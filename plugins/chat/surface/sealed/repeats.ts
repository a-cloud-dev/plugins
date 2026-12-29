import type { Opened } from './keys.ts'
import type { Event } from './state.ts'
import { packed, type SurfaceStore } from './shelf.ts'

const MOST_SESSIONS = 200
const MOST_TURNS = 1_000

type Turns = Record<string, string>
export type Read = { event: Event; opened: Opened }

const boxOf = (room: string, session: string): string => `turns/${room}/${encodeURIComponent(session)}`

const sayingOf = ({ event_id, origin_server_ts, sender }: Event): string => [event_id, origin_server_ts, sender].join(' ')

export async function repeatedIn(store: SurfaceStore, room: string, all: Read[]): Promise<Set<string>> {
  const order = `turns/${room}`
  const boxes = [...new Set(all.map(({ opened }) => boxOf(room, opened.turn.session)))]
  const [listed, ...held] = (await store.get([order, ...boxes])).map((one) => (one ? JSON.parse(new TextDecoder().decode(one)) : null))
  const turns = new Map(boxes.map((box, at): [string, Turns] => [box, held[at] ?? {}]))
  const [repeated, changed] = [new Set<string>(), new Set<string>()]
  for (const { event, opened: { turn: { session, index } } } of all) {
    const box = boxOf(room, session)
    const known = turns.get(box) ?? {}
    if (known[index] === undefined) {
      turns.set(box, { ...known, [index]: sayingOf(event) })
      changed.add(box)
    } else if (known[index] !== sayingOf(event)) repeated.add(event.event_id)
  }
  if (changed.size === 0) return repeated
  const before: string[] = listed ?? []
  const sessions = [...before.filter((box) => !changed.has(box)), ...changed]
  const kept = new Map([...changed].map((box) => [box, packed(Object.fromEntries(Object.entries(turns.get(box) ?? {}).slice(-MOST_TURNS)))]))
  await store.change({ put: kept.set(order, packed(sessions.slice(-MOST_SESSIONS))), delete: sessions.slice(0, -MOST_SESSIONS) }).catch(() => undefined)
  return repeated
}
