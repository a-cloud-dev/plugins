import { PersonMenu, useConnect } from '@/features/connect/light'
import { IconButton } from '@/ui/Button'
import { Icon, type LucideIcon } from '@/ui/Icon'
import { Menu } from '@/ui/Menu'
import { Properties, Property, StatusChip, Surface } from '@/ui/kit'
import { Dot } from '@/ui/kit/Dot'
import { SegmentedControl } from '@/ui/SegmentedControl'
import { cn } from '@/ui/cn'
import { isMe } from '../engine/identity'
import { useEnv } from '../state/env'
import type { Link, ParticipationStatus } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { signalFor } from './palette'
import { LinkIcon, MailIcon, MessageSquareIcon, MoreHorizontalIcon, PaperclipIcon, PencilIcon, Trash2Icon, XIcon } from 'lucide-react'

type Props = {
  occurrence: Occurrence | null
  anchor: { x: number; y: number } | null
  calendarName: string
  calendarColor: string
  canEdit: boolean
  onClose: () => void
  onEdit: () => void
  onDelete: () => void
  onRsvp: (status: ParticipationStatus) => void
}

const LINK_ICONS: Record<Link['kind'], LucideIcon> = { file: PaperclipIcon, mail: MailIcon, chat: MessageSquareIcon, other: LinkIcon }
const RSVP: readonly ParticipationStatus[] = ['accepted', 'tentative', 'declined']

export function EventPopover({ occurrence, anchor, calendarName, calendarColor, canEdit, onClose, onEdit, onDelete, onRsvp }: Props) {
  const { t, fmt, slots, myAddresses } = useEnv()
  const connect = useConnect()
  if (!occurrence || !anchor) return null
  const event = occurrence.source
  const signal = signalFor(occurrence.color ?? calendarColor)
  const guests = Object.entries(event.participants)
  const me = guests.find(([, participant]) => isMe(myAddresses, participant.email))
  const organiser = me?.[1].roles.includes('owner') === true
  const count = (status: ParticipationStatus) => guests.filter(([, participant]) => !participant.roles.includes('owner') && participant.participationStatus === status).length
  const links = Object.entries(event.links)
  const kinds: Array<Link['kind']> = ['file', 'mail', 'chat', 'other']
  const rsvpLabel = (status: ParticipationStatus) => (status === 'accepted' ? t('cal.rsvp.yes') : status === 'declined' ? t('cal.rsvp.no') : t('cal.rsvp.maybe'))
  const myStatus = occurrence.myStatus
  const topicActions = connect.topic(
    {
      title: occurrence.title || t('cal.noTitle'),
      text: occurrence.location || fmt.dateTimeRange(occurrence.startMs, occurrence.endMs, occurrence.allDay, occurrence.startDay, occurrence.endDay),
      people: guests.map(([, participant]) => ({ name: participant.name, email: participant.email })),
    },
    'calendar',
  )
  return (
    <Surface open position={anchor} onClose={onClose} width={416} padding={0} label={occurrence.title || t('cal.noTitle')}>
      <div className="flex flex-col gap-3 p-4">
        <div className="flex items-start gap-2">
          <div className="min-w-0 flex-1">
            <h2 className={cn('flex items-center gap-2 text-md font-semibold break-words', occurrence.myStatus === 'declined' && 'line-through')}>
              <Dot signal={signal} />
              <span className="min-w-0">{occurrence.title || t('cal.noTitle')}</span>
            </h2>
            <p className="mt-0.5 text-sm text-muted-foreground">{fmt.dateTimeRange(occurrence.startMs, occurrence.endMs, occurrence.allDay, occurrence.startDay, occurrence.endDay)}</p>
            {occurrence.recurring ? <p className="text-sm text-muted-foreground">{t('cal.recurring')}</p> : null}
          </div>
          <div className="-mt-1 -mr-1 flex shrink-0">
            {topicActions.length > 0 ? <Menu align="end" trigger={<IconButton small icon={MoreHorizontalIcon} label={t('cal.manage.more', { name: occurrence.title || t('cal.noTitle') })} />} entries={topicActions} /> : null}
            {canEdit ? <IconButton small icon={PencilIcon} label={t('cal.edit')} onClick={onEdit} /> : null}
            {canEdit ? <IconButton small icon={Trash2Icon} label={t('cal.delete')} onClick={onDelete} /> : null}
            <IconButton small icon={XIcon} label={t('cal.close')} onClick={onClose} />
          </div>
        </div>
        {organiser && guests.length > 1 ? <p className="text-sm text-muted-foreground">{t('cal.replies', { accepted: count('accepted'), tentative: count('tentative'), declined: count('declined'), pending: count('needs-action') })}</p> : null}
        <Properties>
          {occurrence.location ? <Property label={t('cal.location')}>{occurrence.location}</Property> : null}
          {guests.length > 0 ? (
            <Property label={t('cal.guests')}>
              <ul className="flex w-full flex-col py-1">
                {guests.map(([key, participant]) => (
                  <li key={key} className="flex justify-between gap-2">
                    <PersonMenu person={{ name: participant.name, email: participant.email }}>
                      <span className="truncate">
                        {participant.name}
                        {participant.roles.includes('owner') ? ` (${t('cal.organizer')})` : ''}
                      </span>
                    </PersonMenu>
                    <span className="shrink-0 text-muted-foreground">{t(`cal.status.${participant.participationStatus}`)}</span>
                  </li>
                ))}
              </ul>
            </Property>
          ) : null}
          <Property label={t('cal.calendar')}>{calendarName}</Property>
        </Properties>
        {links.length > 0 || slots.files || slots.mail || slots.chat
          ? kinds.map((kind) => {
              const custom = kind === 'other' ? undefined : slots[kind === 'file' ? 'files' : kind === 'mail' ? 'mail' : 'chat']
              const own = links.filter(([, link]) => link.kind === kind)
              if (custom) return <div key={kind}>{custom(event)}</div>
              if (own.length === 0) return null
              return (
                <div key={kind} className="flex flex-wrap gap-1.5">
                  {own.map(([key, link]) => (
                    <StatusChip key={key} outlined icon={<Icon icon={LINK_ICONS[kind]} size={14} />} label={link.title} href={link.href} />
                  ))}
                </div>
              )
            })
          : null}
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
    </Surface>
  )
}
