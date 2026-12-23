import { IconButton } from '@/ui/Button'
import { Properties, Property } from '@/ui/kit'
import { Card } from './Card'
import { Dot } from '@/ui/kit/Dot'
import { SegmentedControl } from '@/ui/SegmentedControl'
import { cn } from '@/ui/cn'
import { isMe } from '../engine/identity'
import { useEnv } from '../state/env'
import type { ParticipationStatus } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { alertLabel } from './alerts'
import { signalFor } from './palette'
import { PencilIcon, Trash2Icon, XIcon } from 'lucide-react'

type Props = {
  occurrence: Occurrence | null
  anchor: { x: number; y: number; side?: 'left' | 'right' } | null
  calendarName: string
  calendarColor: string
  canEdit: boolean
  onClose: () => void
  onEdit: () => void
  onDelete: () => void
  onRsvp: (status: ParticipationStatus) => void
}

const RSVP: readonly ParticipationStatus[] = ['accepted', 'tentative', 'declined']

export function EventPopover({ occurrence, anchor, calendarName, calendarColor, canEdit, onClose, onEdit, onDelete, onRsvp }: Props) {
  const { t, fmt, myAddresses } = useEnv()
  if (!occurrence || !anchor) return null
  const event = occurrence.source
  const signal = signalFor(occurrence.color ?? calendarColor)
  const guests = Object.entries(event.participants)
  const me = guests.find(([, participant]) => isMe(myAddresses, participant.email))
  const organiser = me?.[1].roles.includes('owner') === true
  const count = (status: ParticipationStatus) => guests.filter(([, participant]) => !participant.roles.includes('owner') && participant.participationStatus === status).length
  const rsvpLabel = (status: ParticipationStatus) => (status === 'accepted' ? t('cal.rsvp.yes') : status === 'declined' ? t('cal.rsvp.no') : t('cal.rsvp.maybe'))
  const myStatus = occurrence.myStatus
  return (
    <Card at={anchor} side={anchor.side} width={416} label={occurrence.title || t('cal.noTitle')} onClose={onClose}>
      <div className="flex flex-col gap-3 p-4">
        <div className="flex items-start gap-2">
          <div className="min-w-0 flex-1">
            <h2 className={cn('flex items-center gap-2 text-md font-semibold break-words', occurrence.myStatus === 'declined' && 'line-through')}>
              <Dot signal={signal} />
              <span className="min-w-0">{occurrence.title || t('cal.noTitle')}</span>
            </h2>
          </div>
          <div className="-mt-1 -mr-1 flex shrink-0">
            {canEdit && !occurrence.isInvitation ? <IconButton small icon={PencilIcon} label={t('cal.edit')} onClick={onEdit} /> : null}
            {canEdit ? <IconButton small icon={Trash2Icon} label={t('cal.delete')} onClick={onDelete} /> : null}
            <IconButton small icon={XIcon} label={t('cal.close')} onClick={onClose} />
          </div>
        </div>
        <div className="-mt-3 text-sm text-muted-foreground">
          <p>{fmt.dateTimeRange(occurrence.startMs, occurrence.endMs, occurrence.allDay, occurrence.startDay, occurrence.endDay)}</p>
          {occurrence.recurring ? <p>{t('cal.recurring')}</p> : null}
        </div>
        {organiser && guests.length > 1 ? <p className="text-sm text-muted-foreground">{t('cal.replies', { accepted: count('accepted'), tentative: count('tentative'), declined: count('declined'), pending: count('needs-action') })}</p> : null}
        <Properties>
          {occurrence.location ? <Property label={t('cal.location')}>{occurrence.location}</Property> : null}
          {guests.length > 0 ? (
            <Property label={t('cal.guests')}>
              <ul className="flex w-full flex-col py-1">
                {guests.map(([key, participant]) => (
                  <li key={key} className="flex justify-between gap-2">
                      <span className="truncate">
                        {participant.name}
                        {participant.roles.includes('owner') ? ` (${t('cal.organizer')})` : ''}
                      </span>
                    <span className="shrink-0 text-muted-foreground">{t(`cal.status.${participant.participationStatus}`)}</span>
                  </li>
                ))}
              </ul>
            </Property>
          ) : null}
          {occurrence.source.description ? (
            <Property label={t('cal.description')}>
              <span className="max-h-40 overflow-y-auto whitespace-pre-wrap break-words">{occurrence.source.description}</span>
            </Property>
          ) : null}
          {event.alerts.length > 0 ? <Property label={t('cal.notification')}>{event.alerts.map(({ minutesBefore }) => alertLabel(minutesBefore, t)).join(', ')}</Property> : null}
          <Property label={t('cal.calendar')}>{calendarName}</Property>
        </Properties>
        {myStatus !== null && me !== undefined ? (
          <div className="flex items-center gap-3 border-t border-border pt-3">
            <span className="flex-1 text-sm text-muted-foreground">{t('cal.rsvp')}</span>
            <SegmentedControl
              label={t('cal.rsvp')}
              value={myStatus}
              items={RSVP.map((status) => ({ id: status, label: rsvpLabel(status) }))}
              onChange={(id) => {
                const next = RSVP.find((status) => status === id)
                if (next) onRsvp(next)
              }}
            />
          </div>
        ) : null}
      </div>
    </Card>
  )
}
