import type { CalendarInfo } from '../engine/model'
import type { CalendarMessageKey, CalendarTranslator } from '../messages'

const KEYS: Record<string, CalendarMessageKey> = {
  team: 'cal.calendar.team',
  private: 'cal.calendar.private',
  holidays: 'cal.calendar.holidays',
  rooms: 'cal.calendar.rooms',
  sales: 'cal.calendar.sales',
  projects: 'cal.calendar.projects',
  birthdays: 'cal.calendar.birthdays',
}

export function calendarNameKey(id: string): CalendarMessageKey | null {
  return KEYS[id] ?? null
}

export function calendarLabel(calendar: Pick<CalendarInfo, 'id' | 'name' | 'isDefault'>, t: CalendarTranslator): string {
  if (calendar.isDefault === true && calendar.name === 'Personal') return t('cal.calendar.personal')
  return calendar.name
}
