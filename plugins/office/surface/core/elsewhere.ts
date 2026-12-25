import type { Bell } from './bell.ts'
import type { Courier } from './courier.ts'
import type { Told } from './roles.ts'
import type { Roster } from './roster.ts'

export const WAIT_MS = 2500

type Held = { bell: Bell; roster: Roster; courier: Courier; told: Told }

export async function elsewhere({ bell, roster, courier, told }: Held, known: () => boolean, moved: () => Promise<void>): Promise<void> {
  if (await bell.until(known, WAIT_MS)) return
  if (roster.leads()) return moved()
  if (!roster.isLed()) return told.onStale()
  courier.signal('moved')
}
