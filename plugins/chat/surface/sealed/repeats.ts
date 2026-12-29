import type { Event } from './state.ts'
import { packed, type SurfaceStore } from './shelf.ts'

const FROM = 16
const TO = 40

type Turns = Record<string, string>
type Turned = { event: string; turn: string; box: string }

function turnedIn(room: string, { event_id, content }: Event): Turned[] {
  const text = typeof content === 'object' && content !== null && 'ciphertext' in content ? content.ciphertext : null
  if (typeof text !== 'string' || text.length < TO) return []
  const turn = text.slice(FROM, TO)
  return [{ event: event_id, turn, box: `turns/${room}/${turn.charCodeAt(0)}` }]
}

export async function repeatedIn(store: SurfaceStore, room: string, events: Event[]): Promise<Set<string>> {
  const all = events.flatMap((event) => turnedIn(room, event))
  const names = [...new Set(all.map(({ box }) => box))]
  const held = await store.get(names)
  const boxes = new Map(names.map((name, at): [string, Turns] => [name, held[at] ? JSON.parse(new TextDecoder().decode(held[at])) : {}]))
  const [repeated, changed] = [new Set<string>(), new Set<string>()]
  for (const { event, turn, box } of all) {
    const turns = boxes.get(box) ?? {}
    if (turns[turn] === undefined) {
      boxes.set(box, { ...turns, [turn]: event })
      changed.add(box)
    } else if (turns[turn] !== event) repeated.add(event)
  }
  if (changed.size > 0) await store.change({ put: new Map([...changed].map((name) => [name, packed(boxes.get(name))])) }).catch(() => undefined)
  return repeated
}
