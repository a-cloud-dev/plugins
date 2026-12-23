import type { MenuEntry } from '@/ui/Menu'
import { Dot } from '@/ui/kit/Dot'
import type { CalendarEnv } from '../state/env'
import { CALENDAR_COLORS, signalFor } from './palette'

export function colorEntries(t: CalendarEnv['t'], own: string | null, home: string, onColor: (color: string | null) => void): MenuEntry[] {
  return [
    { id: 'default', label: t('cal.color.default'), icon: <Dot signal={signalFor(home)} />, checked: own === null, onSelect: () => onColor(null) },
    ...CALENDAR_COLORS.map((color) => ({ id: color.signal, label: t(`cal.color.${color.signal}`), icon: <Dot signal={color.signal} />, checked: own !== null && signalFor(own) === color.signal, onSelect: () => onColor(color.hex) })),
  ]
}
