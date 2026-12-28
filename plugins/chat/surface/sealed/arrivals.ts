import type { Standing } from './keys.ts'

export type Arrival = { person: string; device: string; at: string | null }

export function arrivalsIn(before: Arrival[], people: Standing[], now: string): Arrival[] {
  const fresh = people.flatMap(({ person, devices }) => {
    const isKnown = before.some((one) => one.person === person)
    const isNew = (id: string) => !before.some((one) => one.person === person && one.device === id)
    return devices.filter((device) => device.isVouched && isNew(device.id)).map((device): Arrival => ({ person, device: device.id, at: isKnown ? now : null }))
  })
  return fresh.length === 0 ? before : [...before, ...fresh]
}
