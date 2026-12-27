import { de, en, type ParsedResult } from 'chrono-node'
import type { RecurrenceRule } from '../engine/model'
import { dayNumberOf, formatLocalDate } from '../engine/time'

const TIMES = /(?:\bfor\s+)?\b(\d{1,3})\s*(?:times|mal|x)\b/i
const UNTIL = /\b(?:until|till|bis(?:\s+(?:zum|ein(?:schließlich|schl\.)))?)\s+/gi
const AFTER_DATE = /\s+(?=(?:at|um|from|von|with|mit|in|im)\s|\d{1,2}(?::\d\d|\s?[ap]m\b|\s*[-–]\s*\d|\s+uhr\b))/i

export type RepeatEnd = { end: Pick<RecurrenceRule, 'until' | 'count'>; text: string }

function isDay({ index, start }: ParsedResult): boolean {
  return index === 0 && !start.isCertain('hour') && (start.isCertain('day') || start.isCertain('weekday') || start.isCertain('month'))
}

export function takeRepeatEnd(text: string, now: Date): RepeatEnd {
  const times = TIMES.exec(text)
  if (times) return { end: { count: Math.max(1, Number(times[1])) }, text: text.replace(TIMES, ' ') }
  const reference = { instant: now, timezone: 0 }
  for (const match of text.matchAll(UNTIL)) {
    const from = match.index + match[0].length
    const said = text.slice(from).split(AFTER_DATE)[0] ?? ''
    const found = [en, de].flatMap((language) => language.parse(said, reference, { forwardDate: true }).filter(isDay)).sort((a, b) => b.text.length - a.text.length)[0]
    if (found) return { end: { until: `${formatLocalDate(dayNumberOf(found.start.date().getTime()))}T23:59:59` }, text: `${text.slice(0, match.index)} ${text.slice(from + found.text.length)}` }
  }
  return { end: {}, text }
}
