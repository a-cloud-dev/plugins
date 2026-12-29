import type { Event } from './state.ts'
import type { Keys, Opened } from './keys.ts'
import { Refused } from './post.ts'
import { repeatedIn } from './repeats.ts'
import { codeOf, type SurfaceStore } from './shelf.ts'

export async function openedIn(keys: Keys, store: SurfaceStore, room: string, events: Event[]): Promise<Map<string, Opened | string>> {
  const found = new Map<string, Opened | string>()
  for (const event of events) {
    const opened = await keys.opens(room, JSON.stringify(event)).then((told): Opened => JSON.parse(told), codeOf)
    if (opened === 'overtaken') throw new Refused(opened)
    found.set(event.event_id, opened)
  }
  const readable = events.flatMap((event) => {
    const opened = found.get(event.event_id)
    return typeof opened === 'object' ? [{ event, opened }] : []
  })
  for (const event of await repeatedIn(store, room, readable)) {
    const opened = found.get(event)
    if (typeof opened === 'object' && opened.trust !== 'nobody') found.set(event, { ...opened, trust: 'repeated' })
  }
  return found
}
