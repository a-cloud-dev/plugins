export function percentOf(received: number, total: number | null): number | null {
  if (total === null || total <= 0) return null
  return Math.min(100, Math.floor((received / total) * 100))
}

export function shouldReport(previous: number | null, next: number | null): boolean {
  return next !== previous
}
