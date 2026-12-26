import type { Saving } from '../core/saving.ts'
import type { Session } from '../core/session.ts'
import type { Area } from './app.ts'
import { placeOf } from './standing.ts'

const LOOK_MS = 250
const REST_MS = 2000
const LATE_MS = 15_000
const SHORT_MS = 500
const AGAIN_MS = 5000
const MOST_TIMES = 5

const asks = (): boolean => document.querySelector('[role=dialog], [role=menu], input:focus') !== null

export function renewed(surface: Area, session: Session, saving: Saving): void {
  const began = Date.now()
  let touched = began
  let times = 0
  let next = 0
  let looks = false
  saving.store.set({ renewing: true })
  const touch = () => void (touched = Date.now())
  const rests = () => Date.now() - touched >= (Date.now() - began > LATE_MS ? SHORT_MS : REST_MS)
  const free = () => rests() && !asks() && !session.busy()
  const look = async () => {
    await saving.now()
    const { state } = saving.store.get()
    if (state === 'gone') return stop()
    if (!['saved', 'locked'].includes(state) || saving.unsaved || !free()) return
    surface.send('renew', await placeOf(session))
    times += 1
    next = Date.now() + AGAIN_MS
    if (times === MOST_TIMES) stop()
  }
  const timer = setInterval(() => {
    if (looks || Date.now() < next || !free()) return
    looks = true
    void look().finally(() => (looks = false))
  }, LOOK_MS)
  surface.onMessage(({ type }) => type === 'renewed' && free() && saving.store.set({ renewing: false }))
  const stop = () => {
    clearInterval(timer)
    removeEventListener('keydown', touch, true)
    removeEventListener('pointerdown', touch, true)
  }
  addEventListener('keydown', touch, true)
  addEventListener('pointerdown', touch, true)
}
