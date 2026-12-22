import { call } from '@/http/client'
import { readStored, writeStored } from '@/ui/hooks/useStoredValue'
import type { BirthdayRange, BirthdayView } from '@/types/api'
import { makeEvent } from '../engine/build'
import { READ_ONLY_RIGHTS, type CalendarEvent, type CalendarInfo } from '../engine/model'
import { MS_DAY } from '../engine/time'
import { CALENDAR_COLORS } from '../ui/palette'

export const BIRTHDAYS_ID = 'birthdays'
const MAX_DAYS = 800
const STORAGE_KEY = 'calendar.birthdays.hidden'

export function birthdaysVisible(): boolean {
  try {
    return readStored(STORAGE_KEY) !== '1'
  } catch {
    return true
  }
}

export function rememberBirthdays(visible: boolean): void {
  try {
    writeStored(STORAGE_KEY, visible ? '0' : '1')
  } catch {
    return
  }
}

export function birthdayCalendar(name: string): CalendarInfo {
  const pink = CALENDAR_COLORS.find((color) => color.signal === 'pink') ?? CALENDAR_COLORS[0]
  return { id: BIRTHDAYS_ID, name, color: pink?.hex ?? '', kind: 'holidays', rights: READ_ONLY_RIGHTS, isVisible: birthdaysVisible(), owner: null, timeZone: null, virtual: true }
}

export function birthdayEvent(view: BirthdayView, openLabel: string): CalendarEvent {
  return makeEvent(`${BIRTHDAYS_ID}:${view.id}:${view.date}`, {
    uid: `${view.uid}@birthday`,
    calendarId: BIRTHDAYS_ID,
    title: view.age === null ? view.name : `${view.name} (${view.age})`,
    start: `${view.date}T00:00:00`,
    duration: 'P1D',
    showWithoutTime: true,
    timeZone: null,
    kind: 'birthday',
    freeBusyStatus: 'free',
    links: { contact: { kind: 'other', title: openLabel, href: `/contacts?book=${encodeURIComponent(view.addressBookId)}&uid=${encodeURIComponent(view.uid)}` } },
  })
}

function isoDay(ms: number): string {
  return new Date(ms).toISOString().slice(0, 10)
}

export async function loadBirthdays(fromMs: number, toMs: number, openLabel: string): Promise<CalendarEvent[]> {
  const to = Math.min(toMs, fromMs + (MAX_DAYS - 1) * MS_DAY)
  const query = new URLSearchParams({ from: isoDay(fromMs), to: isoDay(to) })
  const range = await call<BirthdayRange>('get', `/contacts/birthdays?${query.toString()}`)
  return range.birthdays.map((view) => birthdayEvent(view, openLabel))
}
