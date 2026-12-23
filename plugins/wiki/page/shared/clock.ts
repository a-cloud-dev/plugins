const two = (value: number): string => String(value).padStart(2, '0')

export const asDay = (date: Date): string => `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`

export const times = (): { value: string; label: string }[] =>
  Array.from({ length: 48 }, (_, half) => `${two(Math.floor(half / 2))}:${half % 2 === 0 ? '00' : '30'}`).map((time) => ({ value: time, label: time }))

export function instant(day: string, time: string): string | null {
  const date = new Date(`${day}T${time}:00`)
  return day === '' || Number.isNaN(date.getTime()) ? null : date.toISOString()
}

export function withDay(before: string, day: string): string | null {
  const date = new Date(before)
  return instant(day, `${two(date.getHours())}:${two(date.getMinutes())}`)
}
