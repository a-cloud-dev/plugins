import { dayKey, isoAt } from './clock.ts'

export type Reminder = { text: string; at: string }

const UNITS: Record<string, number> = { min: 60, hour: 3600, day: 86_400, week: 604_800 }
const UNIT = '(minutes?|mins?|minuten?|hours?|stunden?|days?|tag(?:en?)?|weeks?|wochen?)'

const seconds = (unit: string): number => {
  if (unit.startsWith('min')) return UNITS.min ?? 0
  if (unit.startsWith('h') || unit.startsWith('st')) return UNITS.hour ?? 0
  return (unit.startsWith('w') ? UNITS.week : UNITS.day) ?? 0
}

const MORNING = 9

type Clock = { hours: number; minutes: number }

function clockOf(hours: string | undefined, minutes: string | undefined, half: string | undefined): Clock | null {
  if (hours === undefined) return { hours: MORNING, minutes: 0 }
  const hour = Number(hours)
  const shifted = half === 'pm' && hour < 12 ? hour + 12 : half === 'am' && hour === 12 ? 0 : hour
  const minute = Number(minutes ?? 0)
  return shifted > 23 || minute > 59 ? null : { hours: shifted, minutes: minute }
}

const CLOCK = '(?:(?:at|um)?\\s*(\\d{1,2})(?::(\\d{2}))?\\s*(am|pm)?(?:\\s*uhr)?)'

export function readReminder(typed: string, now = Date.now()): Reminder | null {
  const text = typed.trim().replace(/^(me|mich)\s+/i, '').replace(/^(to|an|daran,?)\s+/i, '')
  const kept = (rest: string) => rest.trim().replace(/^["“„]|["”“]$/g, '').trim()

  const ahead = new RegExp(`^(.*?)\\s*\\bin\\s+(\\d{1,4}|an?|einer|einem)\\s+${UNIT}$`, 'i').exec(text)
  if (ahead) {
    const amount = Number(ahead[2]) || 1
    const at = new Date(now + amount * seconds((ahead[3] ?? '').toLowerCase()) * 1000).toISOString()
    return kept(ahead[1] ?? '') === '' ? null : { text: kept(ahead[1] ?? ''), at }
  }

  const named = new RegExp(`^(.*?)\\s+(tomorrow|morgen|today|heute|\\d{4}-\\d{2}-\\d{2})(?:\\s+${CLOCK})?$`, 'i').exec(text)
  if (named) {
    const word = (named[2] ?? '').toLowerCase()
    const day = /^\d/.test(word) ? word : dayKey(now + (word === 'tomorrow' || word === 'morgen' ? 86_400_000 : 0))
    const clock = clockOf(named[3], named[4], named[5]?.toLowerCase())
    return clock && kept(named[1] ?? '') !== '' ? { text: kept(named[1] ?? ''), at: isoAt(day, clock.hours, clock.minutes) } : null
  }

  const timed = /^(.*?)\s+(?:at|um)\s+(\d{1,2})(?::(\d{2}))?\s*(am|pm)?(?:\s*uhr)?$/i.exec(text)
  if (!timed || kept(timed[1] ?? '') === '') return null
  const clock = clockOf(timed[2], timed[3], timed[4]?.toLowerCase())
  if (!clock) return null
  const today = isoAt(dayKey(now), clock.hours, clock.minutes)
  const at = Date.parse(today) > now ? today : isoAt(dayKey(now + 86_400_000), clock.hours, clock.minutes)
  return { text: kept(timed[1] ?? ''), at }
}

export const REMINDERS = ['in20', 'in60', 'in180', 'tomorrow', 'monday'] as const
export type ReminderChoice = (typeof REMINDERS)[number]

export function reminderAt(choice: ReminderChoice, now = Date.now()): string {
  if (choice === 'tomorrow') return isoAt(dayKey(now + 86_400_000), MORNING, 0)
  if (choice === 'monday') {
    const ahead = (8 - new Date(now).getDay()) % 7 || 7
    return isoAt(dayKey(now + ahead * 86_400_000), MORNING, 0)
  }
  return new Date(now + Number(choice.slice(2)) * 60_000).toISOString()
}
