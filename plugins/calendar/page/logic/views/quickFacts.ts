import type { Interval } from '@/schedule/types'
import { formatLocalDate, MS_MINUTE } from '../engine/time'
import type { QuickParse } from '../nlp/parse'
import { choiceForRule, ruleForChoice } from '../state/repeat'
import type { ViewState } from '../state/viewState'

export function quickFacts(quick: NonNullable<ViewState['quick']>, parsed: QuickParse | null) {
  const { own = {} } = quick
  const interval = own.interval ?? derivedInterval(quick, parsed)
  const heard = parsed?.recurrence ?? undefined
  const date = formatLocalDate(Math.floor(interval.start / 1440))
  const rule = own.repeat === undefined ? heard : ruleForChoice(own.repeat, date, heard)
  return { interval, title: parsed?.title || quick.title, location: own.location ?? parsed?.location ?? '', rule, repeat: rule ? choiceForRule(rule, date) : ('none' as const) }
}

export function derivedInterval(quick: NonNullable<ViewState['quick']>, parsed: QuickParse | null): Interval {
  if (parsed?.startLocal != null) {
    const start = Math.round(parsed.startLocal / MS_MINUTE)
    const end = parsed.endLocal != null ? Math.round(parsed.endLocal / MS_MINUTE) : start + (parsed.allDay ? 1440 : quick.minutes)
    return { start, end: Math.max(end, start + (parsed.allDay ? 1440 : 15)), allDay: parsed.allDay }
  }
  return quick.interval
}

export function hasWords(quick: ViewState['quick']): boolean {
  return quick !== null && [quick.title, quick.own?.location, quick.description].some((text) => (text ?? '').trim() !== '')
}
