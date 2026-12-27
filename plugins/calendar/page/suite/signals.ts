import type { CalendarInfo } from '@/engine/model'
import { signalFor } from '@/ui/palette'
import type { Signal } from '@/theme/signal'

export const signalsOf = (calendars: readonly CalendarInfo[]): ReadonlyMap<string, Signal> => new Map(calendars.map(({ id, color }) => [id, signalFor(color)]))
