export type Part = { page: number; from: number; to: number; total: number }

export function turning(part: Part | null, go: (page: string) => void) {
  if (part === null) return {}
  const { page, ...shown } = part
  return { page: shown, onPage: (way: 'previous' | 'next') => go(String(page + (way === 'next' ? 1 : -1)).replace(/^0$/, '')) }
}
