const DAY = 86_400

export function dayText(seconds: number | null): string {
  if (seconds === null) return ''
  const date = new Date(seconds * 1000)
  const month = String(date.getMonth() + 1).padStart(2, '0')
  const day = String(date.getDate()).padStart(2, '0')
  return `${date.getFullYear()}-${month}-${day}`
}

export function startOfDay(text: string): number | null {
  const parsed = Date.parse(`${text}T00:00:00`)
  return Number.isNaN(parsed) ? null : Math.floor(parsed / 1000)
}

export function endOfDay(text: string): number | null {
  const start = startOfDay(text)
  return start === null ? null : start + DAY - 1
}
