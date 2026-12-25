import { Button } from '@/ui/Button'
import { Properties, Property } from '@/ui/kit'
import type { Participant, ParticipationStatus, Proposed } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { isMe } from '../engine/identity'
import { useEnv } from '../state/env'
import { isStanding } from '../state/proposal'
import { reminderText } from '../state/reminders'
import { richOf } from '../text/rich'
import { Linked, RichView } from '../text/RichView'
import { proposedText } from './Propose'
import { FileButton } from './Files'
import { fileKey, filesOf } from './links'

const REPLIES = [
  ['accepted', 'cal.replies.accepted'],
  ['tentative', 'cal.replies.tentative'],
  ['declined', 'cal.replies.declined'],
  ['needs-action', 'cal.replies.pending'],
] as const

type Accepting = { occurrence: Occurrence; onAccept: ((proposed: Proposed) => void) | null }

function Guest({ participant, occurrence, onAccept }: { participant: Participant } & Accepting) {
  const env = useEnv()
  const { t } = env
  const proposed = participant.proposed && !isStanding(participant.proposed, occurrence) ? participant.proposed : null
  const notes = [participant.roles.includes('owner') ? t('cal.organizer') : '', participant.roles.includes('optional') ? t('cal.guests.optional') : ''].filter(Boolean)
  return (
    <li>
      <div className="flex justify-between gap-2">
      <span className="truncate" title={participant.email}>
        {participant.name || participant.email}
        {notes.length > 0 ? ` (${notes.join(', ')})` : ''}
      </span>
      <span className="shrink-0 text-muted-foreground">{t(`cal.status.${participant.participationStatus}`)}</span>
      </div>
      {participant.note ? <p className="text-xs break-words text-muted-foreground">{participant.note}</p> : null}
      {proposed ? (
        <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
          <span className="min-w-0 text-muted-foreground">{t('cal.propose.theirs', { when: proposedText(proposed, env, occurrence.allDay) })}</span>
          {onAccept ? <Button onClick={() => onAccept(proposed)}>{t('cal.propose.accept')}</Button> : null}
        </div>
      ) : null}
    </li>
  )
}

function Guests({ guests, isHidden, ...accepting }: { guests: readonly Participant[]; isHidden: boolean } & Accepting) {
  const { t, myAddresses } = useEnv()
  if (guests.length === 0) return null
  const count = (status: ParticipationStatus) => guests.filter((guest) => !guest.roles.includes('owner') && guest.participationStatus === status).length
  const isMine = guests.some((guest) => guest.roles.includes('owner') && isMe(myAddresses, guest.email))
  return (
    <Property label={t('cal.guests')}>
      <div className="w-full py-1">
        {isMine && guests.length > 1 ? <p className="mb-1 text-xs text-muted-foreground">{REPLIES.filter(([status]) => count(status) > 0).map(([status, key]) => t(key, { n: count(status) })).join(', ')}</p> : null}
        <ul className="flex max-h-40 flex-col overflow-y-auto">{guests.map((guest) => <Guest key={guest.email} participant={guest} {...accepting} />)}</ul>
        {isHidden ? <p className="mt-1 text-xs text-muted-foreground">{t(isMine ? 'cal.guests.hiddenMine' : 'cal.guests.hidden')}</p> : null}
      </div>
    </Property>
  )
}

export function EventDetails({ occurrence, calendarName, onAccept }: { calendarName: string } & Accepting) {
  const env = useEnv()
  const { t } = env
  const { fields } = occurrence
  const rich = richOf(fields)
  const links = Object.values(fields.links).filter(({ href }) => fileKey(href) === null)
  const files = filesOf(Object.values(fields.links))
  return (
    <Properties>
      {fields.location ? <Property label={t('cal.location')}><span className="min-w-0 break-words"><Linked text={fields.location} /></span></Property> : null}
      <Guests guests={Object.values(fields.participants)} isHidden={!fields.guestsMaySee} occurrence={occurrence} onAccept={onAccept} />
      {fields.description ? (
        <Property label={t('cal.description')}>
          <span className="max-h-40 min-w-0 overflow-y-auto break-words whitespace-pre-wrap">{rich === null ? <Linked text={fields.description} /> : <RichView html={rich} />}</span>
        </Property>
      ) : null}
      {files.length > 0 ? <Property label={t('cal.files')}><span className="-ml-2 flex min-w-0 flex-col items-start">{files.map((link) => <FileButton key={link.href} link={link} eventId={occurrence.eventId} />)}</span></Property> : null}
      {links.length > 0 ? <Property label={t('cal.links')}><span className="flex min-w-0 flex-col items-start">{links.map((link) => <Linked key={link.href} text={link.href} />)}</span></Property> : null}
      {fields.alerts.length > 0 ? <Property label={t('cal.notification')}>{fields.alerts.map(({ minutesBefore }) => reminderText(minutesBefore, occurrence.allDay, env)).join(', ')}</Property> : null}
      {fields.freeBusyStatus === 'free' ? <Property label={t('cal.status')}>{t('cal.free')}</Property> : null}
      {fields.privacy === 'public' ? null : <Property label={t('cal.visibility')}>{t(`cal.visibility.${fields.privacy}`)}</Property>}
      <Property label={t('cal.calendar')}>{calendarName}</Property>
    </Properties>
  )
}
