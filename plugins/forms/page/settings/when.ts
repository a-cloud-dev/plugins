const two = (part: number): string => String(part).padStart(2, '0')

export function localOf(moment: string | null): { day: string; time: string } {
  if (moment === null) return { day: '', time: '' }
  const at = new Date(moment)
  return { day: `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}`, time: `${two(at.getHours())}:${two(at.getMinutes())}` }
}

export function momentOf(day: string, time: string, otherwise: string): string | null {
  if (day === '') return null
  const at = new Date(`${day}T${time || otherwise}:00`)
  return Number.isNaN(at.getTime()) ? null : at.toISOString()
}
