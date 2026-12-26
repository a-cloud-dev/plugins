import { useState } from 'react'
import { useFocusRegistry } from './hooks/useFocusRegistry'
import { useIsPhone } from './hooks/useMediaQuery'
import { useMinuteClock } from './hooks/useMinuteClock'
import { DayPopover, type DayAsked } from './schedule/DayPopover'
import { EntryList } from './schedule/EntryList'
import { MonthGrid } from './schedule/MonthGrid'
import { ScheduleTextContext } from './schedule/context'
import { makeFormatter } from './schedule/format'
import { itemKeyHandler } from './schedule/itemKeys'
import { itemsOf, spanOfInterval } from './schedule/items'
import type { Emit } from './schedule/machine'
import { daysFrom, monthWeekStarts, timeGridDays, weekdayShown } from './schedule/range'
import { dayNumberOf, dayOfIso, formatLocalDate, zoneTable } from './schedule/time'
import { TimeGrid } from './schedule/TimeGrid'
import { besideEntry } from './schedule/beside'
import type { ScheduleAnchor, ScheduleGridProps, ScheduleLane, ScheduleWorkHours } from './schedule/types'

export type { ScheduleAction, ScheduleAnchor, ScheduleChange, ScheduleDraft, ScheduleEntry, ScheduleGridProps, ScheduleLabels, ScheduleLane, ScheduleSpan, ScheduleView, ScheduleWorkHours } from './schedule/types'

const LIST_DAYS = 14
const SLOT_MINUTES = 30
const SLOT_LENGTH = 60
const DAY_MINUTES = 1440
const NO_LANES: readonly ScheduleLane[] = []
const NO_WEEKDAYS: readonly number[] = []
const WORK_HOURS: ScheduleWorkHours = Object.fromEntries([1, 2, 3, 4, 5].map((day) => [day, [[540, 1080]]]))

export function ScheduleGrid(props: ScheduleGridProps) {
  const phone = useIsPhone()
  const now = useMinuteClock()
  const registry = useFocusRegistry()
  const [asked, setAsked] = useState<DayAsked | null>(null)
  const { view, timeZone: zone, labels, weekStart = 1, hiddenWeekdays = NO_WEEKDAYS, selectedKey = null, newColor = 'blue', onCreate, onChange, onOpen } = props
  const anchor = dayOfIso(props.date)
  const today = dayNumberOf(zoneTable(zone).instantToLocal(now))
  const items = itemsOf(props.entries, zone, now)
  const itemMap = new Map(items.map((item) => [item.key, item]))
  const text = { fmt: makeFormatter(props.locale, zone), labels, zone }
  const onItemKey = itemKeyHandler({ items, zone, registry, onSelect: props.onSelect, onOpen, onChange, onDelete: props.onDelete })
  const openItem = (key: string, at: ScheduleAnchor) => onOpen?.(key, at)
  const onEmit = (emit: Emit, at: ScheduleAnchor) => {
    if (emit.kind === 'click-event') openItem(emit.id, besideEntry(document.querySelector(`[data-occ="${CSS.escape(emit.id)}"]`), at, window.innerWidth))
    else if (emit.kind === 'create') onCreate?.(spanOfInterval(emit.interval, zone), at)
    else if (emit.kind === 'move') onChange?.(emit.id, spanOfInterval(emit.interval, zone), { kind: 'move', copy: emit.copy })
    else if (emit.kind === 'resize') onChange?.(emit.id, spanOfInterval(emit.interval, zone), { kind: 'resize', copy: false })
    else if (emit.kind === 'click-slot') {
      const { allDay, minute } = emit.cell
      const start = Math.floor(minute / (allDay ? DAY_MINUTES : SLOT_MINUTES)) * (allDay ? DAY_MINUTES : SLOT_MINUTES)
      onCreate?.(spanOfInterval({ start, end: start + (allDay ? DAY_MINUTES : props.slotMinutes ?? SLOT_LENGTH), allDay }, zone), at)
    }
  }
  const shared = { now, items, itemMap, selectedId: selectedKey, canCreate: onCreate !== undefined, canChange: onChange !== undefined, onEmit, onItemKey, register: registry.register }
  const showDay = (day: number) => props.onDate?.(formatLocalDate(day))
  const onSmallMonth = (emit: Emit, at: ScheduleAnchor) => (emit.kind === 'click-slot' ? showDay(Math.floor(emit.cell.minute / DAY_MINUTES)) : onEmit(emit, at))
  const openDay = (day: number) => props.onOpenDay?.(formatLocalDate(day))

  if (view === 'list') {
    const days = daysFrom(anchor, props.dayCount ?? LIST_DAYS)
    return (
      <ScheduleTextContext value={text}>
        <EntryList key={props.listKey} onEnd={props.onListEnd} days={days} today={today} items={items} emptyText={labels.empty} onOpen={openItem} onAction={props.onAction} />
      </ScheduleTextContext>
    )
  }
  if (view === 'month') {
    const hidden = daysFrom(anchor, 7).some((day) => weekdayShown(day, hiddenWeekdays)) ? hiddenWeekdays : NO_WEEKDAYS
    return (
      <ScheduleTextContext value={text}>
        <div className="flex h-full flex-col">
          <div className={phone ? 'h-75 flex-none' : 'min-h-0 flex-1'}>
            <MonthGrid
              {...shared}
              weekStarts={monthWeekStarts(anchor, weekStart)}
              anchorMonth={anchor}
              compact={phone}
              chosenDay={phone ? anchor : null}
              onEmit={phone ? onSmallMonth : onEmit}
              hiddenWeekdays={hidden}
              weekNumbers={props.weekNumbers ?? false}
              onGotoDay={phone ? showDay : openDay}
              onMore={setAsked}
            />
          </div>
          {asked ? <DayPopover key={asked.day} {...asked} items={items} onOpen={openItem} onGotoDay={openDay} onClose={() => setAsked(null)} /> : null}
          {phone ? (
            <div className="min-h-0 flex-1 border-t border-border">
              <EntryList days={[anchor]} today={today} items={items} emptyText={labels.emptyDay} onOpen={openItem} onAction={props.onAction} />
            </div>
          ) : null}
        </div>
      </ScheduleTextContext>
    )
  }
  const days = timeGridDays(view, anchor, props.dayCount ?? 1, weekStart, hiddenWeekdays)
  return (
    <ScheduleTextContext value={text}>
      <TimeGrid
        {...shared}
        days={days}
        hourHeight={props.hourHeight ?? 48}
        draft={props.draft ?? null}
        suggestion={props.suggestion ?? null}
        newColor={newColor}
        lanes={props.lanes ?? NO_LANES}
        secondZone={props.secondTimeZone ?? null}
        workHours={props.workHours ?? WORK_HOURS}
        scrollKey={`${view}:${days.length}`}
        showWeek={view === 'week' && (props.weekNumbers ?? false)}
        onGotoDay={openDay}
      />
    </ScheduleTextContext>
  )
}
