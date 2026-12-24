import { UserIcon, UserRoundXIcon, XIcon } from 'lucide-react'
import { cn } from '@/ui/cn'
import { Avatar } from '@/ui/Avatar'
import { IconButton } from '@/ui/Button'
import { PersonPicker } from '@/ui/PersonPicker'
import { useTargetPeople } from '../data/useTargetPeople'
import type { GuestTimes } from '../data/useGuestTimes'
import type { Guest } from '../state/editorDraft'
import { isMailAddress } from '../state/named'
import { useEnv } from '../state/env'
import type { GuestTime } from '../state/guestTimes'

type Props = { guests: readonly Guest[]; times: GuestTimes; onChange: (guests: Guest[]) => void }

const TIME = { free: 'cal.guests.free', maybe: 'cal.guests.maybe', busy: 'cal.guests.busy', unknown: 'cal.people.unknown' } as const

function ByMail() {
  const { t, myMail } = useEnv()
  return <span className={cn('block truncate text-xs', myMail === null ? 'font-medium text-destructive' : 'text-muted-foreground')}>{t(myMail === null ? 'cal.guests.noMail' : 'cal.guests.byMail')}</span>
}

function TimeOf({ time }: { time: GuestTime }) {
  const { t } = useEnv()
  return <span className={cn('block truncate text-xs', time === 'busy' ? 'font-medium text-destructive' : 'text-muted-foreground')}>{t(TIME[time])}</span>
}

export function GuestFields({ guests, times, onChange }: Props) {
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
              {isMailAddress(guest.email) ? <ByMail /> : null}
              {times.has(guest.email) ? <TimeOf time={times.get(guest.email) ?? 'unknown'} /> : null}
            </span>
            {guest.optional ? <span className="text-xs text-muted-foreground">{t('cal.guests.optional')}</span> : null}
            <IconButton small icon={guest.optional ? UserRoundXIcon : UserIcon} aria-pressed={guest.optional === true} label={t(guest.optional ? 'cal.guests.makeRequired' : 'cal.guests.makeOptional', { name: guest.name })} onClick={() => replace(guest.email, { ...guest, optional: !guest.optional })} />
            <IconButton small icon={XIcon} label={t('cal.guests.remove', { name: guest.name })} onClick={() => replace(guest.email, null)} />
          </li>
        ))}
      </ul>
    </section>
  )
}
