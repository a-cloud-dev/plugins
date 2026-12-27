import { de, en, type ParsedResult } from 'chrono-node'
import type { RecurrenceRule, Weekday } from '../engine/model'
import { WEEKDAYS } from '../engine/model'
import { dayNumberOf, isoWeekday, MS_DAY, MS_HOUR } from '../engine/time'
import { writeOutClock, writeOutDates } from './clock-words'
import { isBareRange, writeOutHours } from './hours'
import { findRecurrence } from './recurrence-phrases'
import { takeRepeatEnd } from './repeat-end'

export type QuickParse = {
  title: string
  startLocal: number | null
  endLocal: number | null
  allDay: boolean
  location: string
  participants: string[]
  recurrence: RecurrenceRule | null
  language: 'de' | 'en'
}

const DAYPART_ONLY = /^(?:mittag|mittags|morgens|abends|nachmittags|vormittags|nachts|noon|morning|evening|afternoon|night|tonight)$/i
const LOCATION = /\s+(?:im|in der|in dem|in|bei|at|@)\s+(\p{L}[^\n]*)$/iu
const WHO = String.raw`(?:[\w.+-]+@[\w-]+(?:\.[\w-]+)+|\p{Lu}[\p{L}'-]*(?:\s+\p{Lu}[\p{L}'-]*)*)`
const BETWEEN = String.raw`(?:\s*[,&]\s*|\s+(?:und|and)\s+)`
const PARTICIPANTS = new RegExp(String.raw`\b(?:mit|with)\s+(${WHO}(?:${BETWEEN}${WHO})*)`, 'u')
const SEPARATOR = new RegExp(BETWEEN, 'u')
const CONNECTORS = /^(?:um|am|at|on|von|ab|from|für|for|,|-)\s+|\s+(?:um|am|at|on|von|ab|from|für|for|,|-)$/i
const DEFAULT_HOUR = 9
const ALL_DAY_WORDS = /\b(?:ganztägig|ganztags|all[- ]day)\b/i

function pickLanguage(text: string, now: Date, preferred: 'de' | 'en'): { results: ParsedResult[]; language: 'de' | 'en' } {
  const reference = { instant: now, timezone: 0 }
  const options = { forwardDate: true }
  const german = de.parse(text, reference, options)
  const english = en.parse(text, reference, options)
  const length = (list: ParsedResult[]) => list.reduce((sum, item) => sum + item.text.length, 0)
  if (length(german) === length(english)) return preferred === 'de' ? { results: german, language: 'de' } : { results: english, language: 'en' }
  return length(german) > length(english) ? { results: german, language: 'de' } : { results: english, language: 'en' }
}

function nextWeekday(todayDay: number, wanted: Weekday): number {
  const target = WEEKDAYS.indexOf(wanted) + 1
  return todayDay + ((target - isoWeekday(todayDay) + 7) % 7)
}

function clean(text: string): string {
  let out = text.replace(/\s{2,}/g, ' ').trim()
  for (let i = 0; i < 3; i += 1) out = out.replace(CONNECTORS, '').trim()
  return out
}

function fieldsToLocal(result: ParsedResult['start']): number {
  return result.date().getTime()
}

export function parseQuick(input: string, nowLocal: number, preferred: 'de' | 'en', isTask = false): QuickParse {
  let text = input
  const recurrence = findRecurrence(text)
  if (recurrence) text = `${text.slice(0, recurrence.index)} ${text.slice(recurrence.index + recurrence.text.length)}`
  text = text.replace(ALL_DAY_WORDS, ' ')
  const now = new Date(nowLocal)
  text = writeOutDates(text, now)
  const last = recurrence ? takeRepeatEnd(text, now) : { end: {}, text }
  text = writeOutClock(last.text)
  const dates = pickLanguage(text, now, preferred).results.filter((result) => !isBareRange(result.text))
  text = writeOutHours(text, dates, dates.length > 0 || recurrence !== null)
  const { results, language } = pickLanguage(text, now, preferred)
  const usable = results.filter((result) => !DAYPART_ONLY.test(result.text.trim()) && !isBareRange(result.text))
  const found = usable[0]
  let startLocal: number | null = found ? fieldsToLocal(found.start) : null
  let timedByDefault = false
  const hasTime = found ? found.start.isCertain('hour') : false
  let endLocal: number | null = found?.end ? fieldsToLocal(found.end) : null
  if (found) text = `${text.slice(0, found.index)} ${text.slice(found.index + found.text.length)}`
  const location = isTask ? null : LOCATION.exec(text)
  let place = ''
  if (location) {
    place = (location[1] ?? '').trim()
    text = text.slice(0, location.index)
  }
  const names = PARTICIPANTS.exec(text)
  const participants = names ? (names[1] ?? '').split(SEPARATOR).filter(Boolean) : []
  const today = dayNumberOf(nowLocal)
  if (recurrence && startLocal === null) {
    const day = recurrence.anchor ? nextWeekday(today, recurrence.anchor) : today
    startLocal = day * MS_DAY + DEFAULT_HOUR * MS_HOUR
    timedByDefault = !isTask
  } else if (recurrence?.anchor && startLocal !== null) {
    const anchored = nextWeekday(today, recurrence.anchor)
    const moved = (anchored - dayNumberOf(startLocal)) * MS_DAY
    startLocal += moved
    if (endLocal !== null) endLocal += moved
  }
  const allDay = startLocal !== null && !hasTime && !timedByDefault
  if (startLocal !== null && allDay) {
    startLocal = dayNumberOf(startLocal) * MS_DAY
    endLocal = endLocal === null ? null : dayNumberOf(endLocal) * MS_DAY + MS_DAY
  }
  if (endLocal !== null && startLocal !== null && endLocal <= startLocal) endLocal = startLocal + MS_HOUR
  return {
    title: clean(text),
    startLocal,
    endLocal,
    allDay,
    location: place,
    participants,
    recurrence: recurrence ? { ...recurrence.rule, ...last.end } : null,
    language,
  }
}
