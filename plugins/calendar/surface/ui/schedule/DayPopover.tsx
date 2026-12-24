import type { SyntheticEvent } from 'react'
import { Popover } from '../Popover'
import { cn } from '../cn'
import { Dot } from '../kit/Dot'
import { RowButton } from '../kit/RowButton'
import { besideEntry } from './beside'
import { useScheduleText } from './context'
import { compareItems, type Item } from './items'
import type { ScheduleAnchor } from './types'

export type DayAsked = { day: number; target: HTMLElement }

type Props = DayAsked & {
  items: readonly Item[]
  onOpen: (key: string, at: ScheduleAnchor) => void
  onGotoDay: (day: number) => void
  onClose: () => void
}

const stop = (event: SyntheticEvent) => event.stopPropagation()

export function DayPopover({ day, target, items, onOpen, onGotoDay, onClose }: Props) {
  const { fmt, labels } = useScheduleText()
  const ofDay = items.filter((item) => item.startDay <= day && item.endDay > day).sort(compareItems)
  const close = () => {
    target.focus()
    onClose()
  }
  const leave = (next: () => void) => {
    close()
    next()
  }
  const open = (key: string) => {
    const { left, top } = target.getBoundingClientRect()
    leave(() => onOpen(key, besideEntry(target, { x: left, y: top }, window.innerWidth)))
  }
  return (
    <Popover target={target} open onOpenChange={(isOpen) => (isOpen ? undefined : close())} side="top" align="center" padding="normal" width={260} label={fmt.dayLong(day)} focus="frame" restoreFocus={false}>
      <div onDoubleClick={stop} onContextMenu={stop}>
        <RowButton className="mb-1 justify-center font-semibold" onClick={() => leave(() => onGotoDay(day))}>
          {fmt.dayLong(day)}
        </RowButton>
        <ul className="scroll-thin max-h-80 overflow-y-auto" aria-label={labels.list}>
          {ofDay.map(({ key, entry, allDay, startMs, isPast }) => (
            <li key={key}>
              <RowButton title={entry.title || labels.untitled} onClick={() => open(key)}>
                <Dot signal={entry.color} />
                <span className="flex-none text-muted-foreground">{allDay ? labels.allDay : fmt.timeTight(startMs)}</span>
                <span className={cn('min-w-0 truncate font-medium', isPast && 'text-muted-foreground', entry.declined && 'text-muted-foreground line-through')}>{entry.title || labels.untitled}</span>
              </RowButton>
            </li>
          ))}
        </ul>
      </div>
    </Popover>
  )
}
