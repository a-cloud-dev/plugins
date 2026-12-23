const QUIET_MS = 160
const NOTCH_PX = 100
const NOTCH_PAUSE_MS = 180

export type WheelMemory = { lastAt: number; steppedAt: number; sum: number; isSpent: boolean }
export type Turn = { deltaX: number; deltaY: number; at: number; ctrlKey: boolean }

export const RESTING: WheelMemory = { lastAt: -Infinity, steppedAt: -Infinity, sum: 0, isSpent: false }

export function turned(memory: WheelMemory, turn: Turn): { memory: WheelMemory; step: -1 | 0 | 1 } {
  if (turn.ctrlKey || Math.abs(turn.deltaX) >= Math.abs(turn.deltaY)) return { memory, step: 0 }
  const isNew = turn.at - memory.lastAt > QUIET_MS
  const isNotch = Math.abs(turn.deltaY) >= NOTCH_PX
  const sum = (isNew ? 0 : memory.sum) + turn.deltaY
  const isSpent = isNew ? false : memory.isSpent
  const mayStep = isNotch ? turn.at - memory.steppedAt >= NOTCH_PAUSE_MS : !isSpent && Math.abs(sum) >= NOTCH_PX
  if (!mayStep) return { memory: { ...memory, lastAt: turn.at, sum, isSpent }, step: 0 }
  return { memory: { lastAt: turn.at, steppedAt: turn.at, sum: 0, isSpent: true }, step: turn.deltaY > 0 ? 1 : -1 }
}
