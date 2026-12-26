import { PencilIcon, Trash2Icon, XIcon } from 'lucide-react'
import { Button, IconButton } from '@/ui/Button'
import { cn } from '@/ui/cn'
import { Dot } from '@/ui/kit/Dot'
import type { CalendarInfo, Proposed, Said } from '../engine/model'
import { isOff, type Occurrence } from '../engine/occurrence'
import { MS_DAY, zoneTable } from '../engine/time'
import { useEnv } from '../state/env'
import { mayChange } from '../state/forward'
import { ruleText } from '../state/repeatText'
import { Answer } from './Answer'
import { Card } from './Card'
import { EventDetails } from './EventDetails'
import { EventMenu } from './EventMenu'
import { JoinButton } from './JoinButton'
import { signalFor } from './palette'

type Props = {
  occurrence: Occurrence | null
  anchor: { x: number; y: number; side?: 'left' | 'right' } | null
  calendars: readonly CalendarInfo[]
  onClose: () => void
  onEdit: () => void
  onDelete: () => void
  onCopy: (calendarId: string) => void
  onColor: (color: string | null) => void
  onForward: () => void
  onWrite: () => void
  onRsvp: (said: Said) => void
  onAccept: (proposed: Proposed) => void
}

function When({ occurrence }: { occurrence: Occurrence }) {
  const { t, fmt, locale } = useEnv()
  const { zone, startMs, endMs, source, fields } = occurrence
  const rule = source.recurrenceRules[0]
  const endZone = occurrence.fields.endTimeZone ?? zone
  const isElsewhere = !occurrence.allDay && zone !== null && endZone !== null && (fmt.timeIn(startMs, zone) !== fmt.time(startMs) || fmt.timeIn(endMs, endZone) !== fmt.time(endMs))
  const said = (ms: number, place: string) => t('cal.ft.timeIn', { time: `${fmt.weekdayShort(Math.floor(zoneTable(place).instantToLocal(ms) / MS_DAY))} ${fmt.timeIn(ms, place)}`, zone: place.replaceAll('_', ' ') })
  return (
    <div className="-mt-3 text-sm text-muted-foreground">
      <p>{fmt.dateTimeRange(startMs, endMs, occurrence.allDay, occurrence.startDay, occurrence.endDay)}</p>
      {isElsewhere ? <p>{endZone === zone ? t('cal.ft.timeIn', { time: `${fmt.timeIn(startMs, zone)} – ${fmt.timeIn(endMs, zone)}`, zone: zone.replaceAll('_', ' ') }) : `${said(startMs, zone)} – ${said(endMs, endZone)}`}</p> : null}
      {rule ? <p>{ruleText(rule, source.start.slice(0, 10), { t, fmt, locale })}</p> : null}
      {fields.status === 'cancelled' ? <p className="text-destructive">{t('cal.cancelled')}</p> : null}
    </div>
  )
}

export function EventPopover({ occurrence, anchor, calendars, onClose, onEdit, onDelete, onCopy, onColor, onForward, onWrite, onRsvp, onAccept }: Props) {
  const { t } = useEnv()
  if (!occurrence || !anchor) return null
  const calendar = calendars.find((candidate) => candidate.id === occurrence.calendarId)
  const canEdit = calendar?.rights.mayWriteAll === true
  const isCalledOff = occurrence.isInvitation && occurrence.status === 'cancelled'
  const title = occurrence.title || t('cal.noTitle')
  return (
    <Card at={anchor} side={anchor.side} width={416} label={title} focus="frame" onClose={onClose}>
      <div className="flex max-h-[min(80dvh,40rem)] flex-col">
        <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-4">
          <div className="flex items-start gap-2">
            <h2 className={cn('flex min-w-0 flex-1 items-center gap-2 text-md font-semibold break-words', isOff(occurrence) && 'line-through')}>
              <Dot signal={signalFor(occurrence.color ?? calendar?.color ?? '')} />
              <span className="min-w-0">{title}</span>
            </h2>
            <div className="-mt-1 -mr-1 flex shrink-0">
              {canEdit && mayChange(occurrence) ? <IconButton small icon={PencilIcon} label={t('cal.edit')} onClick={onEdit} /> : null}
              {canEdit ? <IconButton small icon={Trash2Icon} label={t('cal.delete')} onClick={onDelete} /> : null}
              <EventMenu occurrence={occurrence} calendars={calendars} canEdit={canEdit} onCopy={onCopy} onColor={onColor} onForward={onForward} onWrite={onWrite} />
              <IconButton small icon={XIcon} label={t('cal.close')} onClick={onClose} />
            </div>
          </div>
          <When occurrence={occurrence} />
          <div className="empty:hidden"><JoinButton fields={occurrence.fields} t={t} /></div>
          <EventDetails occurrence={occurrence} calendarName={calendar?.name ?? ''} onAccept={canEdit && mayChange(occurrence) ? onAccept : null} />
        </div>
        {isCalledOff && canEdit ? <div className="flex justify-end border-t border-border px-4 py-3"><Button onClick={onDelete}>{t('cal.cancelled.remove')}</Button></div> : null}
        {occurrence.isInvitation && !isCalledOff && occurrence.myStatus !== null ? <Answer key={occurrence.id} occurrence={occurrence} status={occurrence.myStatus} onRsvp={onRsvp} /> : null}
      </div>
    </Card>
  )
}
