import type { Desk, Shelf, Told } from './roles.ts'
import type { Roster } from './roster.ts'

export type Relocked = 'saved' | 'others' | 'failed' | 'off'
export type Turn = () => Promise<unknown>

type Room = { desk: Desk; shelf: Shelf; roster: Roster; version: () => string; flushed: () => Promise<boolean>; stored: (version: string) => Promise<boolean>; whole: () => Promise<boolean> }

const LOCKED = /password/i

export async function relocked({ desk, shelf, roster, version, flushed, stored, whole }: Room, set: Turn, back: Turn): Promise<Relocked> {
  if (!(await flushed())) return 'failed'
  if (!roster.isAlone()) return 'others'
  await set()
  const bytes = await desk.agreed(false)
  const kept = await shelf.store(bytes, version())
  if (!kept.version) return await back(), 'failed'
  await ((await stored(kept.version)) ? desk.renew(bytes, false) : whole())
  return 'saved'
}

export async function renewed({ desk, shelf, told }: { desk: Desk; shelf: Shelf; told: Told }, alone: boolean): Promise<string> {
  const { version, bytes } = await shelf.fresh()
  await desk.renew(bytes, alone).catch((cause: unknown) => {
    if (cause instanceof Error && LOCKED.test(cause.message)) told.onLocked()
    throw cause
  })
  return version
}
