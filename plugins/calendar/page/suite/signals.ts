import type { CalendarInfo } from '@/app/engine/model'
import { signalFor } from '@/app/ui/palette'
import type { Signal } from '@/ui/theme/signal'

export const signalsOf = (calendars: readonly CalendarInfo[]): ReadonlyMap<string, Signal> => new Map(calendars.map(({ id, color }) => [id, signalFor(color)]))
