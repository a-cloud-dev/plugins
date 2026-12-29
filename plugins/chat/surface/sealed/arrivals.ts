import type { Standing } from './keys.ts'
import { keep, kept, type SurfaceStore } from './shelf.ts'

const ARRIVALS = 'page/arrivals'

export type Arrival = { person: string; device: string; at: string | null }

export function arrivalsIn(before: Arrival[], people: Standing[], now: string): Arrival[] {
  const fresh = people.flatMap(({ person, devices }) => {
    const isKnown = before.some((one) => one.person === person)
    const isNew = (id: string) => !before.some((one) => one.person === person && one.device === id)
    return devices.filter((device) => device.isVouched && isNew(device.id)).map((device): Arrival => ({ person, device: device.id, at: isKnown ? now : null }))
  })
  return fresh.length === 0 ? before : [...before, ...fresh]
}

export async function arrivalsKept(store: SurfaceStore, people: Standing[]): Promise<Arrival[]> {
  const before = (await kept<Arrival[]>(store, ARRIVALS)) ?? []
  const now = arrivalsIn(before, people, new Date().toISOString())
  if (now.length > before.length) await keep(store, ARRIVALS, now)
  return now
}
