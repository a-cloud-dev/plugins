import { UserIcon, UserRoundXIcon, XIcon } from 'lucide-react'
import { Avatar } from '@/ui/Avatar'
import { IconButton } from '@/ui/Button'
import { PersonPicker } from '@/ui/PersonPicker'
import { useTargetPeople } from '../data/useTargetPeople'
import type { Guest } from '../state/editorDraft'
import { useEnv } from '../state/env'

type Props = { guests: readonly Guest[]; onChange: (guests: Guest[]) => void }

export function GuestFields({ guests, onChange }: Props) {
  const { t, myAddresses } = useEnv()
  const replace = (email: string, next: Guest | null) => onChange(guests.flatMap((guest) => (guest.email === email ? (next ? [next] : []) : [guest])))
  const add = t('cal.guests.add')
  return (
    <section aria-label={t('cal.guests')} className="flex flex-col gap-1">
      <h3 className="text-xs font-medium text-muted-foreground">{t('cal.guests')}</h3>
      <PersonPicker chosen={[]} onChange={(added) => onChange([...guests, ...added])} useMatches={useTargetPeople} exclude={[...myAddresses, ...guests.map((guest) => guest.email)]} label={add} placeholder={add} removeLabel={(name) => t('cal.guests.remove', { name })} />
      <ul className="flex flex-col">
        {guests.map((guest) => (
          <li key={guest.email} className="flex h-row items-center gap-2 rounded-md px-2 hover:bg-accent">
            <Avatar name={guest.name} size={24} />
            <span className="min-w-0 flex-1 truncate text-sm">{guest.name}</span>
            {guest.optional ? <span className="text-xs text-muted-foreground">{t('cal.guests.optional')}</span> : null}
            <IconButton small icon={guest.optional ? UserRoundXIcon : UserIcon} aria-pressed={guest.optional === true} label={t(guest.optional ? 'cal.guests.makeRequired' : 'cal.guests.makeOptional', { name: guest.name })} onClick={() => replace(guest.email, { ...guest, optional: !guest.optional })} />
            <IconButton small icon={XIcon} label={t('cal.guests.remove', { name: guest.name })} onClick={() => replace(guest.email, null)} />
          </li>
        ))}
      </ul>
    </section>
  )
}
