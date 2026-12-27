import { useMemo } from '@a-cloud/ui'
import { useNamedGuests } from '@/data/useNamedGuests'
import { MS_DAY, MS_MINUTE, zoneTable } from '@/engine/time'
import { parseQuick, type QuickParse } from '@/nlp/parse'
import { draftFromInterval, type EditorDraft, type Guest } from '@/state/editorDraft'
import type { CalendarEnv } from '@/state/env'
import { remindersFor } from '@/state/reminders'
import type { ViewState } from '@/state/viewState'
import { guestsOf } from '@/views/guests'
import { quickFacts } from '@/views/pageActions'

export type QuickFacts = ReturnType<typeof quickFacts>
export type QuickState = { parse: (text: string) => QuickParse; parsed: QuickParse | null; facts: QuickFacts | null; guests: Guest[]; named: readonly Guest[]; unclear: readonly string[]; full: () => EditorDraft | null }

export function useQuick(env: CalendarEnv, { quick }: ViewState): QuickState {
  const { displayZone, now, locale } = env
  const nowLocal = zoneTable(displayZone).instantToLocal(now)
  const parse = (text: string) => parseQuick(text, nowLocal, locale)
  const title = quick?.title ?? ''
  const parsed = useMemo(() => (title ? parse(title) : null), [title, Math.floor(nowLocal / MS_DAY), Math.floor(nowLocal / MS_MINUTE), locale])
  const { guests: named, unclear } = useNamedGuests(parsed?.participants ?? [])
  const facts = quick ? quickFacts(quick, parsed) : null
  const guests = quick ? guestsOf(quick, named, env) : []
  const full = () => {
    if (!quick || !facts) return null
    const { interval, title: written, location, repeat, rule } = facts
    const draft = draftFromInterval(interval, quick.calendarId, written, guests)
    return { ...draft, alerts: remindersFor(env.prefs, quick.calendarId, interval.allDay), location, description: quick.description ?? '', repeat, recurrenceRule: rule }
  }
  return { parse, parsed, facts, guests, named, unclear, full }
}

