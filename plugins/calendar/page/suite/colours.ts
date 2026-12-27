import type { CalendarInfo } from '@/app/engine/model'
import type { CalendarEnv } from '@/app/state/env'
import { CALENDAR_COLORS, DEFAULT_COLOR, signalFor } from '@/app/ui/palette'
import type { Signal } from '@/ui/theme/signal'

export const OWN_COLOUR = 'calendar'

export const coloursOf = (home: Signal, t: CalendarEnv['t']) => [{ value: OWN_COLOUR, label: t('cal.color.default'), signal: home }, ...CALENDAR_COLORS.map(({ signal }) => ({ value: signal, label: t(`cal.color.${signal}`), signal }))]

export const shownColour = (hex: string): string => signalFor(hex)

export const hexOf = (chosen: string): string | null => CALENDAR_COLORS.find(({ signal }) => signal === chosen)?.hex ?? null

export function freeColour(calendars: readonly CalendarInfo[]): string {
  const taken = new Set(calendars.map(({ color }) => signalFor(color)))
  return CALENDAR_COLORS.find(({ signal }) => !taken.has(signal))?.hex ?? DEFAULT_COLOR
}
