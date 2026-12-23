import type { Formatter } from '@/ui/schedule/format'
import { MS_DAY } from '../engine/time'

type ZoneOption = { value: string; label: string; text: string }

export const ZONES: readonly string[] = [...new Set(['UTC', ...Intl.supportedValuesOf('timeZone')])].sort()

let held: { key: string; options: readonly ZoneOption[] } = { key: '', options: [] }

export function zoneOptions(ms: number, locale: string, fmt: Formatter): readonly ZoneOption[] {
  const key = `${locale}:${Math.floor(ms / MS_DAY)}`
  if (held.key !== key) {
    held = {
      key,
      options: ZONES.map((zone) => {
        const text = `${zone.replaceAll('_', ' ')} (${fmt.zoneName(zone, ms)})`
        return { value: zone, label: text, text }
      }),
    }
  }
  return held.options
}
