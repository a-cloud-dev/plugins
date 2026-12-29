const two = (value: number): string => String(value).padStart(2, '0')
const MORNING = 8
const WEEK = 7

export const asDay = (date: Date): string => `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`

export function withDay(before: string, day: string): string | null {
  const date = new Date(before)
  const moved = new Date(`${day}T${two(date.getHours())}:${two(date.getMinutes())}:00`)
  return day === '' || Number.isNaN(moved.getTime()) ? null : moved.toISOString()
}

export function mornings(now: Date): { name: 'tomorrow' | 'monday'; at: string }[] {
  const after = (days: number) => new Date(now.getFullYear(), now.getMonth(), now.getDate() + days, MORNING).toISOString()
  const toMonday = (WEEK + 1 - now.getDay()) % WEEK || WEEK
  return [{ name: 'tomorrow', at: after(1) }, ...(toMonday === 1 ? [] : [{ name: 'monday' as const, at: after(toMonday) }])]
}
