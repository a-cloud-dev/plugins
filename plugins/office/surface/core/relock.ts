import type { Bytes, Desk, Kept, Shelf, Told } from './roles.ts'
import type { Roster } from './roster.ts'

export type Relocked = 'saved' | 'others' | 'failed' | 'stuck' | 'off'
export type Turn = () => Promise<unknown>

type Room = {
  desk: Desk
  shelf: Shelf
  roster: Roster
  version: () => string
  flushed: () => Promise<boolean>
  stored: (version: string) => Promise<boolean>
  whole: () => Promise<boolean>
  stop: () => void
}
type Turning = { set: Turn; back: Turn; bytes: () => Promise<Bytes>; store: (bytes: Bytes) => Promise<Kept> }

const LOCKED = /password/i
const UNSTORED: Kept = { outcome: 'failed', version: null }

export async function turned({ set, back, bytes, store }: Turning): Promise<Kept> {
  const kept = await set()
    .then(bytes)
    .then(store)
    .catch(() => UNSTORED)
  if (kept.outcome === 'saved') return kept
  return back().then(
    () => kept,
    () => ({ outcome: 'stuck', version: null }),
  )
}

export async function relocked({ desk, shelf, roster, version, flushed, stored, whole, stop }: Room, set: Turn, back: Turn): Promise<Relocked> {
  if (!(await flushed())) return 'failed'
  if (!roster.isAlone()) return 'others'
  let written: Bytes | null = null
  const bytes = async () => (written = await desk.agreed(false))
  const kept = await turned({ set, back, bytes, store: (all) => shelf.store(all, version()) })
  if (kept.outcome === 'stuck') return stop(), 'stuck'
  if (kept.outcome !== 'saved') return 'failed'
  const isMended = async () => {
    if (!kept.version || !written) return false
    return (await stored(kept.version)) ? desk.renew(written, false).then(() => true) : whole()
  }
  if (!(await isMended().catch(() => false))) stop()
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
