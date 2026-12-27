import type { Frequency, RecurrenceRule, Weekday } from '../engine/model'

const WEEKDAY_WORDS: Record<string, Weekday> = {
  monday: 'mo', mon: 'mo', montag: 'mo', montags: 'mo',
  tuesday: 'tu', tue: 'tu', tues: 'tu', dienstag: 'tu', dienstags: 'tu',
  wednesday: 'we', wed: 'we', mittwoch: 'we', mittwochs: 'we',
  thursday: 'th', thu: 'th', thur: 'th', donnerstag: 'th', donnerstags: 'th',
  friday: 'fr', fri: 'fr', freitag: 'fr', freitags: 'fr',
  saturday: 'sa', sat: 'sa', samstag: 'sa', samstags: 'sa', sonnabend: 'sa',
  sunday: 'su', sun: 'su', sonntag: 'su', sonntags: 'su',
}

const ORDINALS: Record<string, number> = {
  other: 2, second: 2, '2nd': 2, third: 3, '3rd': 3, fourth: 4, '4th': 4,
  zweiten: 2, zweite: 2, dritten: 3, dritte: 3, vierten: 4, vierte: 4,
  zwei: 2, drei: 3, vier: 4,
}

const NTH: Record<string, number> = {
  first: 1, second: 2, third: 3, fourth: 4, last: -1,
  ersten: 1, zweiten: 2, dritten: 3, vierten: 4, letzten: -1,
}

const UNITS: Record<string, Frequency> = {
  day: 'daily', days: 'daily', tag: 'daily', tage: 'daily',
  week: 'weekly', weeks: 'weekly', woche: 'weekly', wochen: 'weekly',
  month: 'monthly', months: 'monthly', monat: 'monthly', monate: 'monthly',
  year: 'yearly', years: 'yearly', jahr: 'yearly', jahre: 'yearly',
}

const DAY = Object.keys(WEEKDAY_WORDS).join('|')
const ORD = Object.keys(ORDINALS).join('|')
const NTHS = Object.keys(NTH).join('|')
const UNIT = Object.keys(UNITS).join('|')
const WORKDAYS: RecurrenceRule = { frequency: 'weekly', byDay: [{ day: 'mo' }, { day: 'tu' }, { day: 'we' }, { day: 'th' }, { day: 'fr' }] }

export type RecurrenceMatch = { rule: RecurrenceRule; text: string; index: number; anchor: Weekday | null }

type Builder = (match: RegExpExecArray) => { rule: RecurrenceRule; anchor: Weekday | null } | null

function weekday(word: string | undefined): Weekday | null {
  return word ? (WEEKDAY_WORDS[word.toLowerCase()] ?? null) : null
}

function number(word: string | undefined): number {
  if (!word) return 1
  return ORDINALS[word.toLowerCase()] ?? (Number.parseInt(word, 10) || 1)
}

const PATTERNS: [RegExp, Builder][] = [
  [new RegExp(`\\b(?:every|jeden|jede)\\s+(${NTHS})\\s+(${DAY})\\s+(?:of the month|im monat)\\b`, 'i'), (m) => {
    const day = weekday(m[2])
    const nth = NTH[(m[1] ?? '').toLowerCase()]
    return day && nth ? { rule: { frequency: 'monthly', byDay: [{ day, nthOfPeriod: nth }] }, anchor: day } : null
  }],
  [new RegExp(`\\b(?:every|jeden|jede)\\s+(?:(${ORD})\\s+)?(${DAY})\\b`, 'i'), (m) => {
    const day = weekday(m[2])
    return day ? { rule: { frequency: 'weekly', interval: number(m[1]), byDay: [{ day }] }, anchor: day } : null
  }],
  [new RegExp(`\\b(?:every|alle)\\s+(\\d+|${ORD})\\s+(${UNIT})\\b`, 'i'), (m) => {
    const frequency = UNITS[(m[2] ?? '').toLowerCase()]
    return frequency ? { rule: { frequency, interval: number(m[1]) }, anchor: null } : null
  }],
  [new RegExp(`\\b(?:every|jeden|jede)\\s+(?:(${ORD})\\s+)?(${UNIT})\\b`, 'i'), (m) => {
    const frequency = UNITS[(m[2] ?? '').toLowerCase()]
    return frequency ? { rule: { frequency, interval: number(m[1]) }, anchor: null } : null
  }],
  [/\b(?:every weekday|weekdays|werktags|jeden werktag|montags bis freitags)\b/i, () => ({ rule: WORKDAYS, anchor: null })],
  [/\b(?:biweekly|zweiwöchentlich|14-tägig)\b/i, () => ({ rule: { frequency: 'weekly', interval: 2 }, anchor: null })],
  [/\b(?:daily|täglich)\b/i, () => ({ rule: { frequency: 'daily' }, anchor: null })],
  [/\b(?:weekly|wöchentlich)\b/i, () => ({ rule: { frequency: 'weekly' }, anchor: null })],
  [/\b(?:monthly|monatlich)\b/i, () => ({ rule: { frequency: 'monthly' }, anchor: null })],
  [/\b(?:yearly|annually|jährlich)\b/i, () => ({ rule: { frequency: 'yearly' }, anchor: null })],
]

export function findRecurrence(text: string): RecurrenceMatch | null {
  for (const [pattern, build] of PATTERNS) {
    const match = pattern.exec(text)
    if (!match) continue
    const built = build(match)
    if (built) return { ...built, text: match[0], index: match.index }
  }
  return null
}
