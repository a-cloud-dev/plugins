import { Fragment, useEffect, useRef } from 'react'
import { CheckIcon, XIcon } from 'lucide-react'
import { IconButton } from '../Button'
import { cn } from '../cn'
import { Dot } from '../kit/Dot'
import { RoundCheck } from '../kit/RoundCheck'
import { RowButton } from '../kit/RowButton'
import { useScheduleText } from './context'
import { compareItems, spokenTitle, type Item } from './items'
import type { ScheduleAnchor } from './types'

const ACTION_ICONS = { accept: CheckIcon, decline: XIcon }

type Props = {
  days: readonly number[]
  today: number
  items: readonly Item[]
  emptyText: string
  onOpen: (key: string, at: ScheduleAnchor) => void
  onAction?: (key: string, action: string) => void
  onEnd?: () => void
}

function End({ days, onEnd }: { days: number; onEnd: () => void }) {
  const mark = useRef<HTMLDivElement>(null)
  useEffect(() => {
    const element = mark.current
    if (!element) return
    const watcher = new IntersectionObserver((seen) => seen.some((entry) => entry.isIntersecting) && onEnd(), { rootMargin: '200px' })
    watcher.observe(element)
    return () => watcher.disconnect()
  }, [days])
  return <div ref={mark} aria-hidden className="h-px" />
}

export function EntryList({ days, today, items, emptyText, onOpen, onAction, onEnd }: Props) {
  const { fmt, labels } = useScheduleText()
  const groups = days.map((day) => ({ day, items: items.filter((item) => item.startDay <= day && item.endDay > day).sort(compareItems) })).filter((group) => group.items.length > 0)
  const end = onEnd ? <End days={days.length} onEnd={onEnd} /> : null
  if (groups.length === 0) return <div className="p-6 text-sm text-muted-foreground"><p>{emptyText}</p>{end}</div>
  return (
    <ul className="scroll-thin h-full overflow-y-auto max-sm:pb-20" aria-label={labels.list}>
      {groups.map((group, at) => (
        <Fragment key={group.day}>
          {fmt.monthYear(group.day) === fmt.monthYear(groups[at - 1]?.day ?? days[0] ?? group.day) ? null : <li className="sticky top-0 z-1 border-b border-border bg-muted px-4 py-1 text-sm font-medium text-muted-foreground md:px-6">{fmt.monthYear(group.day)}</li>}
          <li className="flex gap-4 border-b border-border px-4 py-2 md:px-6">
            <div className={cn('flex w-12 flex-none flex-col md:w-36 md:flex-row md:items-center md:gap-3', group.day === today ? 'text-primary' : 'text-foreground')}>
              <span className="text-lg font-semibold">{fmt.dayNumber(group.day)}</span>
              <span className="text-xs font-medium tracking-wide uppercase">{fmt.weekdayShort(group.day)}</span>
            </div>
            <div className="min-w-0 flex-1">
              {group.items.map(({ key, entry, startMs, endMs, isPast }) => (
                <div key={`${key}@${group.day}`} className="flex items-center">
                  {entry.check ? <span className="-mr-2 -ml-1 flex"><RoundCheck checked={entry.check === 'done'} label={spokenTitle(entry, labels)} signal={entry.color} disabled={!entry.editable} onChange={() => onAction?.(key, 'check')} /></span> : null}
                  <RowButton
                    data-listed={key}
                    className="min-h-row min-w-0 flex-1 flex-wrap gap-x-3 gap-y-0 px-2 py-1"
                    onClick={(event) => {
                      const rect = event.currentTarget.getBoundingClientRect()
                      onOpen(key, { x: rect.left, y: rect.bottom })
                    }}
                  >
                    {entry.check ? null : <Dot signal={entry.color} />}
                    <span className={cn('flex-none text-sm text-muted-foreground max-md:order-2 max-md:w-full md:w-36', entry.check === undefined && 'max-md:pl-5')}>{entry.allDay ? labels.allDay : entry.check ? fmt.time(startMs) : `${fmt.time(startMs)} – ${fmt.time(endMs)}`}</span>
                    <span className={cn('min-w-0 flex-1 truncate font-medium max-md:order-1 max-md:basis-0', isPast && 'text-muted-foreground', entry.declined && 'text-muted-foreground line-through')}>{entry.title || labels.untitled}</span>
                    {entry.detail ? <span className="hidden max-w-56 truncate text-sm text-muted-foreground md:block">{entry.detail}</span> : null}
                  </RowButton>
                  {onAction && entry.actions && entry.actions.length > 0 ? (
                    <div className="flex flex-none">
                      {entry.actions.map((action) => (
                        <IconButton key={action.id} small icon={ACTION_ICONS[action.icon]} label={`${action.label}: ${entry.title || labels.untitled}`} onClick={() => onAction(key, action.id)} />
                      ))}
                    </div>
                  ) : null}
                </div>
              ))}
            </div>
          </li>
        </Fragment>
      ))}
      {end ? <li>{end}</li> : null}
    </ul>
  )
}
