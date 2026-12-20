import { formatterFor, type Formatter } from '@/i18n/format'
import { useLocale } from '@/i18n'

export function useFormatter(): Formatter {
  return formatterFor(useLocale())
}

export function minutesText(minutes: number | null): string {
  if (minutes === null) return ''
  const days = Math.floor(minutes / 480)
  const hours = Math.floor((minutes % 480) / 60)
  const rest = minutes % 60
  return [days ? `${days}d` : '', hours ? `${hours}h` : '', rest ? `${rest}m` : ''].filter(Boolean).join(' ') || '0m'
}

export function parseMinutes(text: string): number | null | undefined {
  const trimmed = text.trim()
  if (trimmed === '') return null
  const parts = [...trimmed.matchAll(/(\d+)\s*([dhm])/gi)]
  if (parts.length === 0 || parts.map((p) => p[0]).join(' ').replace(/\s+/g, '') !== trimmed.replace(/\s+/g, '')) return undefined
  const factor = (unit: string | undefined) => (unit?.toLowerCase() === 'd' ? 480 : unit?.toLowerCase() === 'h' ? 60 : 1)
  return parts.reduce((sum, [, n, u]) => sum + Number(n) * factor(u), 0)
}
