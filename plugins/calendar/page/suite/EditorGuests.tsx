import { Button, Checkbox, List, ListItem, Row, Stack, useState, type ComponentProps } from '@a-cloud/ui'
import type { GuestTimes } from '@/app/data/useGuestTimes'
import { isMe } from '@/app/engine/identity'
import type { ParticipationStatus } from '@/app/engine/model'
import type { Guest } from '@/app/state/editorDraft'
import { useEnv } from '@/app/state/env'
import { isMailAddress } from '@/app/state/named'
import type { EditProps } from './EditorWhen.tsx'
import { Invite } from './Invite.tsx'

type Marks = ComponentProps<'ListItem'>['trailing']

const TIME = { free: 'cal.guests.free', maybe: 'cal.guests.maybe', busy: 'cal.guests.busy', unknown: 'cal.people.unknown' } as const

export type Answers = ReadonlyMap<string, ParticipationStatus>

function Rights({ draft, set }: EditProps) {
  const { t } = useEnv()
  const [isOpen, setOpen] = useState(false)
  const { guestsMayChange, guestsMayInvite, guestsMaySee } = draft
  const given = guestsMayChange ? [t('cal.guests.may.change')] : [...(guestsMayInvite ? [t('cal.guests.may.invite')] : []), ...(guestsMaySee ? [t('cal.guests.may.see')] : [])]
  const line = `${t('cal.guests.rights')}: ${given.join(', ') || t('cal.guests.may.nothing')}`
  return (
    <Stack gap={1}>
      <Row><Button variant="quiet" expanded={isOpen} onPress={() => setOpen(!isOpen)}>{line}</Button></Row>
      {isOpen ? <Boxes draft={draft} set={set} /> : null}
    </Stack>
  )
}

function Boxes({ draft, set }: EditProps) {
  const { t } = useEnv()
  const { guestsMayChange, guestsMayInvite, guestsMaySee } = draft
  return (
    <Stack gap={0}>
      <Checkbox label={t('cal.guests.mayChange')} checked={guestsMayChange} onChange={(next) => set({ guestsMayChange: next })} />
      <Checkbox label={t('cal.guests.mayInvite')} disabled={guestsMayChange} checked={guestsMayChange || guestsMayInvite} onChange={(next) => set({ guestsMayInvite: next })} />
      <Checkbox label={t('cal.guests.maySee')} disabled={guestsMayChange} checked={guestsMayChange || guestsMaySee} onChange={(next) => set({ guestsMaySee: next })} />
    </Stack>
  )
}

export function EditorGuests({ draft, set, times, answers }: EditProps & { times: GuestTimes; answers: Answers }) {
  const { t, myAddresses, myMail } = useEnv()
  const { guests } = draft
  const isAsked = (email: string) => guests.some((guest) => guest.email.toLowerCase() === email.toLowerCase())
  const replace = (email: string, next: Guest | null) => set({ guests: guests.flatMap((guest) => (guest.email === email ? (next ? [next] : []) : [guest])) })
  const about = (guest: Guest) => {
    const time = times.get(guest.email)
    const byMail = isMailAddress(guest.email) && !guest.isHere ? t(myMail === null ? 'cal.guests.noMail' : 'cal.guests.byMail') : ''
    const answer = answers.get(guest.email.toLowerCase())
    return [answer ? t(`cal.status.${answer}`) : '', byMail, time && time !== 'busy' ? t(TIME[time]) : ''].filter(Boolean).join(' · ')
  }
  const marks = (guest: Guest): Marks => [
    ...(guest.optional ? [{ kind: 'text' as const, text: t('cal.guests.optional'), tone: 'muted' as const }] : []),
    ...(times.get(guest.email) === 'busy' ? [{ kind: 'chip' as const, label: t('cal.guests.busy.short'), signal: 'red' as const }] : []),
  ]
  return (
    <Stack gap={2}>
      <Invite guests={[]} unclear={[]} isAsked={isAsked} onChange={(added) => added.length > 0 && set({ guests: [...guests, ...added.filter(({ email }) => !isAsked(email))] })} />
      {guests.length > 0 ? (
        <List label={t('cal.guests')}>
          {guests.map((guest) => {
            const told = about(guest)
            const name = (guest.name || guest.email).slice(0, 100)
            const isSelf = isMe(myAddresses, guest.email)
            return (
              <ListItem
                key={guest.email}
                title={name}
                {...(told ? { description: told } : {})}
                leading={[{ kind: 'avatar', name, size: 'small' }]}
                trailing={marks(guest)}
                actions={[{ id: 'optional', icon: 'user', label: t(guest.optional ? 'cal.guests.makeRequired' : 'cal.guests.makeOptional', { name }), pressed: guest.optional === true }, ...(isSelf ? [] : [{ id: 'remove', icon: 'close' as const, label: t('cal.guests.remove', { name }) }])]}
                onAction={(id) => replace(guest.email, id === 'remove' ? null : { ...guest, optional: !guest.optional })}
              />
            )
          })}
        </List>
      ) : null}
      {guests.length > 0 && !draft.isAsGuest ? <Rights draft={draft} set={set} /> : null}
    </Stack>
  )
}
