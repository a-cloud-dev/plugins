import type { CalendarInfo } from '@/engine/model'

export function choiceOf(calendars: readonly CalendarInfo[]) {
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  const home = writable.find((calendar) => calendar.isDefault) ?? writable[0]
  return { home: home?.id ?? '', options: writable.map(({ id, name }) => ({ value: id, label: name.slice(0, 500) })) }
}
