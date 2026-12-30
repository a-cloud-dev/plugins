const SETTLE_MS = 1500
const SETTLE_MS_PER_CHAR = 1 / 800
const LATEST_MS = 10_000

export const settlesIn = (sinceMs: number, size: number): number => Math.max(0, Math.min(LATEST_MS - sinceMs, SETTLE_MS + size * SETTLE_MS_PER_CHAR))
