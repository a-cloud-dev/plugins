import type { LockState, Timers } from './types'

const LOCK_ATTEMPTS = 8
const LOCK_RETRY_MS = 300

type Held = {
  lock: { acquire: (fileId: number, connection: string) => Promise<LockState>; release: (fileId: number, connection: string) => Promise<void> }
  fileId: number
  connection: string
  timers: Timers
  waiting: (by: string | null) => void
  run: () => Promise<boolean>
  drained: () => Promise<void>
}

export async function withLock(held: Held): Promise<boolean> {
  for (let attempt = 0; attempt < LOCK_ATTEMPTS; attempt += 1) {
    const state = await held.lock.acquire(held.fileId, held.connection)
    if (state.held) {
      held.waiting(null)
      const done = await held.run()
      await held.drained()
      await held.lock.release(held.fileId, held.connection)
      return done
    }
    held.waiting(state.by ?? null)
    await new Promise<void>((resolve) => held.timers.later(resolve, LOCK_RETRY_MS * (attempt + 1)))
  }
  held.waiting(null)
  return false
}
