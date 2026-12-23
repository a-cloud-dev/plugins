import { CopyIcon } from 'lucide-react'
import { Properties, Property } from '@/ui/kit'
import type { Participant, ParticipationStatus } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { isMe } from '../engine/identity'
import { useEnv } from '../state/env'
import { alertLabel } from './alerts'
import { copyText } from './copy'
import { piecesOf } from './links'

function Linked({ text }: { text: string }) {
  const { t } = useEnv()
  return piecesOf(text).map((piece, index) =>
    piece.isLink ? (
      <button key={index} type="button" title={t('cal.copyLink')} aria-label={`${t('cal.copyLink')}: ${piece.text}`} onClick={() => copyText(piece.text, t)} className="cursor-pointer rounded-sm text-left break-all text-primary underline underline-offset-2 outline-none focus-visible:ring-2 focus-visible:ring-ring/40">
        {piece.text}
        <CopyIcon className="ml-1 inline size-3" aria-hidden />
      </button>
    ) : (
      <span key={index}>{piece.text}</span>
    ),
  )
}

function Guest({ participant }: { participant: Participant }) {
  const { t } = useEnv()
  const notes = [participant.roles.includes('owner') ? t('cal.organizer') : '', participant.roles.includes('optional') ? t('cal.guests.optional') : ''].filter(Boolean)
  return (
    <li className="flex justify-between gap-2">
      <span className="truncate" title={participant.email}>
        {participant.name || participant.email}
        {notes.length > 0 ? ` (${notes.join(', ')})` : ''}
      </span>
      <span className="shrink-0 text-muted-foreground">{t(`cal.status.${participant.participationStatus}`)}</span>
    </li>
  )
}

function Guests({ guests }: { guests: readonly Participant[] }) {
  const { t, myAddresses } = useEnv()
  if (guests.length === 0) return null
  const count = (status: ParticipationStatus) => guests.filter((guest) => !guest.roles.includes('owner') && guest.participationStatus === status).length
  const isMine = guests.some((guest) => guest.roles.includes('owner') && isMe(myAddresses, guest.email))
  return (
    <Property label={t('cal.guests')}>
      <div className="w-full py-1">
        {isMine && guests.length > 1 ? <p className="mb-1 text-xs text-muted-foreground">{t('cal.replies', { accepted: count('accepted'), tentative: count('tentative'), declined: count('declined'), pending: count('needs-action') })}</p> : null}
        <ul className="flex max-h-40 flex-col overflow-y-auto">{guests.map((guest) => <Guest key={guest.email} participant={guest} />)}</ul>
      </div>
    </Property>
  )
}

export function EventDetails({ occurrence, calendarName }: { occurrence: Occurrence; calendarName: string }) {
  const { t } = useEnv()
  const { fields } = occurrence
  const links = Object.values(fields.links)
  return (
    <Properties>
      {fields.location ? <Property label={t('cal.location')}><span className="min-w-0 break-words"><Linked text={fields.location} /></span></Property> : null}
      <Guests guests={Object.values(fields.participants)} />
      {fields.description ? (
        <Property label={t('cal.description')}>
          <span className="max-h-40 min-w-0 overflow-y-auto break-words whitespace-pre-wrap"><Linked text={fields.description} /></span>
        </Property>
      ) : null}
      {links.length > 0 ? <Property label={t('cal.links')}><span className="flex min-w-0 flex-col items-start">{links.map((link) => <Linked key={link.href} text={link.href} />)}</span></Property> : null}
      {fields.alerts.length > 0 ? <Property label={t('cal.notification')}>{fields.alerts.map(({ minutesBefore }) => alertLabel(minutesBefore, t)).join(', ')}</Property> : null}
      {fields.freeBusyStatus === 'free' ? <Property label={t('cal.status')}>{t('cal.free')}</Property> : null}
      {fields.privacy === 'public' ? null : <Property label={t('cal.visibility')}>{t(`cal.visibility.${fields.privacy}`)}</Property>}
      <Property label={t('cal.calendar')}>{calendarName}</Property>
    </Properties>
  )
}
