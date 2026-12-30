const two = (value: number): string => String(value).padStart(2, '0')

export const asDay = (date: Date): string => `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`

export function instant(day: string, time: string): string | null {
  const date = new Date(`${day}T${time}:00`)
  return day === '' || Number.isNaN(date.getTime()) ? null : date.toISOString()
}

export function timeIn(zone: string, locale: string): string {
  if (zone === '') return ''
  try {
    return new Intl.DateTimeFormat(locale, { hour: '2-digit', minute: '2-digit', timeZone: zone }).format(new Date())
  } catch {
    return ''
  }
}
