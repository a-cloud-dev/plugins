import { UserIcon, UserRoundXIcon, XIcon } from 'lucide-react'
import { cn } from '@/ui/cn'
import { Avatar } from '@/ui/Avatar'
import { IconButton } from '@/ui/Button'
import { Checkbox } from '@/ui/Fields'
import { PersonPicker } from '@/ui/PersonPicker'
import { useTargetPeople } from '../data/useTargetPeople'
import type { GuestTimes } from '../data/useGuestTimes'
import { isMe } from '../engine/identity'
import type { EditorDraft, Guest } from '../state/editorDraft'
import { isMailAddress } from '../state/named'
import { useEnv } from '../state/env'
import type { GuestTime } from '../state/guestTimes'

export type GuestRights = Pick<EditorDraft, 'guestsMayInvite' | 'guestsMaySee' | 'guestsMayChange'>

type Props = { guests: readonly Guest[]; rights: GuestRights | null; times: GuestTimes; onChange: (guests: Guest[]) => void; onRights: (rights: Partial<GuestRights>) => void }

const TIME = { free: 'cal.guests.free', maybe: 'cal.guests.maybe', busy: 'cal.guests.busy', unknown: 'cal.people.unknown' } as const

function ByMail() {
  const { t, myMail } = useEnv()
  return <span className={cn('block truncate text-xs', myMail === null ? 'font-medium text-destructive' : 'text-muted-foreground')}>{t(myMail === null ? 'cal.guests.noMail' : 'cal.guests.byMail')}</span>
}

function TimeOf({ time }: { time: GuestTime }) {
  const { t } = useEnv()
  return <span className={cn('block truncate text-xs', time === 'busy' ? 'font-medium text-destructive' : 'text-muted-foreground')}>{t(TIME[time])}</span>
}

function Rights({ rights, onRights }: Pick<Props, 'onRights'> & { rights: GuestRights }) {
  const { t } = useEnv()
  const { guestsMayChange, guestsMayInvite, guestsMaySee } = rights
  return (
    <div role="group" aria-label={t('cal.guests.rights')} className="mt-1 grid gap-1 px-2">
      <Checkbox label={t('cal.guests.mayChange')} checked={guestsMayChange} onChange={(event) => onRights({ guestsMayChange: event.target.checked })} />
      <Checkbox label={t('cal.guests.mayInvite')} disabled={guestsMayChange} checked={guestsMayChange || guestsMayInvite} onChange={(event) => onRights({ guestsMayInvite: event.target.checked })} />
      <Checkbox label={t('cal.guests.maySee')} disabled={guestsMayChange} checked={guestsMayChange || guestsMaySee} onChange={(event) => onRights({ guestsMaySee: event.target.checked })} />
    </div>
  )
}

export function GuestFields({ guests, rights, times, onChange, onRights }: Props) {
  const { t, myAddresses } = useEnv()
  const replace = (email: string, next: Guest | null) => onChange(guests.flatMap((guest) => (guest.email === email ? (next ? [next] : []) : [guest])))
  const add = t('cal.guests.add')
  return (
    <section aria-label={t('cal.guests')} className="flex flex-col gap-1">
      <h3 className="text-xs font-medium text-muted-foreground">{t('cal.guests')}</h3>
      <PersonPicker chosen={[]} onChange={(added) => onChange([...guests, ...added])} useMatches={useTargetPeople} exclude={[...myAddresses, ...guests.map((guest) => guest.email)]} label={add} placeholder={add} removeLabel={(name) => t('cal.guests.remove', { name })} />
      <ul aria-live="polite" className="flex flex-col">
        {guests.map((guest) => (
          <li key={guest.email} className="flex min-h-12 items-center gap-2 rounded-md px-2 hover:bg-accent">
            <Avatar name={guest.name} size={24} />
            <span className="min-w-0 flex-1 text-sm">
              <span className="block truncate">{guest.name}</span>
              {isMailAddress(guest.email) && !guest.isHere ? <ByMail /> : null}
              {times.has(guest.email) ? <TimeOf time={times.get(guest.email) ?? 'unknown'} /> : null}
            </span>
            {guest.optional ? <span className="text-xs text-muted-foreground">{t('cal.guests.optional')}</span> : null}
            <IconButton small icon={guest.optional ? UserRoundXIcon : UserIcon} aria-pressed={guest.optional === true} label={t(guest.optional ? 'cal.guests.makeRequired' : 'cal.guests.makeOptional', { name: guest.name })} onClick={() => replace(guest.email, { ...guest, optional: !guest.optional })} />
            {isMe(myAddresses, guest.email) ? null : <IconButton small icon={XIcon} label={t('cal.guests.remove', { name: guest.name })} onClick={() => replace(guest.email, null)} />}
          </li>
        ))}
      </ul>
      {guests.length > 0 && rights ? <Rights rights={rights} onRights={onRights} /> : null}
    </section>
  )
}
