const FORTH = ['ArrowRight', 'ArrowDown', 'PageDown', ' ', 'Enter']
const BACK = ['ArrowLeft', 'ArrowUp', 'PageUp', 'Backspace']

export function turnedTo(key: string, page: number, count: number): number | null {
  if (key === 'Home') return 1
  if (key === 'End') return count
  if (FORTH.includes(key)) return Math.min(count, page + 1)
  return BACK.includes(key) ? Math.max(1, page - 1) : null
}
