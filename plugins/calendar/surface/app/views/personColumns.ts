import type { Occurrence } from '../engine/occurrence'
import type { CalendarInfo } from '../engine/model'
import { MS_DAY, MS_MINUTE, zoneTable } from '../engine/time'
import type { ScheduleLane } from '@/ui/ScheduleGrid'

export type Block = { key: string; start: number; end: number; tentative: boolean; occurrence: Occurrence | null }
export type Placed = Block & { column: number; columns: number }
export type PersonColumn = { key: string; name: string; isKnown: boolean; open: Array<readonly [number, number]>; blocks: Placed[] }

const SHORTEST = 15
const DAY = 1440

export function placed(blocks: readonly Block[]): Placed[] {
  const sorted = [...blocks].sort((a, b) => a.start - b.start || b.end - a.end)
  const done: Placed[] = []
  let group: Placed[] = []
  let ends: number[] = []
  const close = () => {
    done.push(...group.map((block) => ({ ...block, columns: ends.length })))
    group = []
    ends = []
  }
  for (const block of sorted) {
    if (group.length > 0 && ends.every((end) => end <= block.start)) close()
    const free = ends.findIndex((end) => end <= block.start)
    const column = free < 0 ? ends.length : free
    ends[column] = Math.max(block.end, block.start + SHORTEST)
    group.push({ ...block, column, columns: 1 })
  }
  close()
  return done
}

type Asked = { lanes: readonly ScheduleLane[]; occurrences: readonly Occurrence[]; calendars: readonly CalendarInfo[]; known: ReadonlySet<string>; day: number; zone: string }

export function columnsOf({ lanes, occurrences, calendars, known, day, zone }: Asked): PersonColumn[] {
  const table = zoneTable(zone)
  const minute = (ms: number) => Math.min(DAY, Math.max(0, Math.round((table.instantToLocal(ms) - day * MS_DAY) / MS_MINUTE)))
  const within = (start: number, end: number) => end > start
  const ownerOf = new Map(calendars.map((calendar) => [calendar.id, calendar.owner ?? 'me']))
  return lanes.map((lane) => {
    const own = occurrences
      .filter((found) => !found.allDay && found.myStatus !== 'declined' && ownerOf.get(found.calendarId) === lane.key)
      .map((found): Block => ({ key: found.id, start: minute(found.startMs), end: minute(found.endMs), tentative: found.status === 'tentative', occurrence: found }))
    const isTold = (start: number, end: number) => own.some((block) => block.start <= start && end <= block.end)
    const busy = lane.busy
      .map((span, index): Block => ({ key: `busy${index}`, start: minute(Date.parse(span.start)), end: minute(Date.parse(span.end)), tentative: span.tentative === true, occurrence: null }))
      .filter((block) => !isTold(block.start, block.end))
    return {
      key: lane.key,
      name: lane.name,
      isKnown: lane.key === 'me' || known.has(lane.key),
      open: (lane.open ?? []).map((span) => [minute(Date.parse(span.start)), minute(Date.parse(span.end))] as const).filter(([start, end]) => within(start, end)),
      blocks: placed([...own, ...busy].filter((block) => within(block.start, block.end))),
    }
  })
}
