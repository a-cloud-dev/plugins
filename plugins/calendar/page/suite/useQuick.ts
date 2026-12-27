import { useMemo } from '@a-cloud/ui'
import { useNamedGuests } from '@/app/data/useNamedGuests'
import { MS_DAY, MS_MINUTE, zoneTable } from '@/app/engine/time'
import { parseQuick, type QuickParse } from '@/app/nlp/parse'
import { draftFromInterval, type EditorDraft, type Guest } from '@/app/state/editorDraft'
import type { CalendarEnv } from '@/app/state/env'
import { remindersFor } from '@/app/state/reminders'
import { choiceForRule } from '@/app/state/repeat'
import type { ViewState } from '@/app/state/viewState'
import { guestsOf } from '@/app/views/guests'
import { derivedInterval } from '@/app/views/pageActions'
import type { Interval } from '@/ui/schedule/machine'

export type QuickState = { parse: (text: string) => QuickParse; parsed: QuickParse | null; interval: Interval | null; guests: Guest[]; named: readonly Guest[]; unclear: readonly string[]; full: () => EditorDraft | null }

export function useQuick(env: CalendarEnv, { quick }: ViewState): QuickState {
  const { displayZone, now, locale } = env
  const nowLocal = zoneTable(displayZone).instantToLocal(now)
  const parse = (text: string) => parseQuick(text, nowLocal, locale)
  const title = quick?.title ?? ''
  const parsed = useMemo(() => (title ? parse(title) : null), [title, Math.floor(nowLocal / MS_DAY), Math.floor(nowLocal / MS_MINUTE), locale])
  const { guests: named, unclear } = useNamedGuests(parsed?.participants ?? [])
  const interval = quick ? derivedInterval(quick, parsed) : null
  const guests = quick ? guestsOf(quick, named, env) : []
  const full = () => {
    if (!quick || !interval) return null
    const draft = draftFromInterval(interval, quick.calendarId, parsed?.title || quick.title, guests)
    const rule = parsed?.recurrence ?? undefined
    return { ...draft, alerts: remindersFor(env.prefs, quick.calendarId, interval.allDay), location: parsed?.location ?? '', description: quick.description ?? '', repeat: rule ? choiceForRule(rule, draft.startDate) : ('none' as const), recurrenceRule: rule }
  }
  return { parse, parsed, interval, guests, named, unclear, full }
}

