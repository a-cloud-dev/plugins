import { Button, Checkbox, List, ListItem, Row, Stack, useState, type ComponentProps } from '@a-cloud/ui'
import { isMe } from '@/engine/identity'
import { MS_MINUTE, zoneTable } from '@/engine/time'
import type { ParticipationStatus } from '@/engine/model'
import type { Guest } from '@/state/editorDraft'
import { useEnv } from '@/state/env'
import { without } from '@/state/groups'
import { isMailAddress } from '@/state/named'
import type { EditProps } from './EditorWhen.tsx'
import { Invite } from './Invite.tsx'
import type { Help } from './useBeside.tsx'

type Marks = ComponentProps<'ListItem'>['trailing']

const TIME = { free: 'cal.guests.free', unknown: 'cal.people.unknown' } as const
const HINDERED = { busy: ['cal.guests.busy', 'red'], maybe: ['cal.guests.maybe', 'amber'] } as const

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

function Better({ help: { next, take, find } }: { help: Help }) {
  const { t, fmt, displayZone } = useEnv()
  const time = (minute: number) => fmt.time(zoneTable(displayZone).localToInstant(minute * MS_MINUTE))
  return (
    <Stack gap={1}>
      {next ? <Row><Button onPress={() => take(next)}>{t('cal.ft.next', { time: `${fmt.dayMedium(Math.floor(next.start / 1440))}, ${time(next.start)}` })}</Button></Row> : null}
      <Row><Button variant="quiet" onPress={find}>{t('cal.ft.title')}</Button></Row>
    </Stack>
  )
}

export function EditorGuests({ draft, set, help, answers }: EditProps & { help: Help; answers: Answers }) {
  const { t, myAddresses, myMail } = useEnv()
  const { guests } = draft
  const { times } = help
  const isAsked = (email: string) => guests.some((guest) => guest.email.toLowerCase() === email.toLowerCase())
  const replace = (email: string, next: Guest) => set({ guests: guests.map((guest) => (guest.email === email ? next : guest)) })
  const about = (guest: Guest) => {
    if (guest.isGroup) return t('cal.guests.group.invited', { n: guests.filter(({ memberOf }) => memberOf === guest.email).length })
    const time = times.get(guest.email)
    const byMail = isMailAddress(guest.email) && !guest.isHere ? t(myMail === null ? 'cal.guests.noMail' : 'cal.guests.byMail') : ''
    const answer = answers.get(guest.email.toLowerCase())
    return [answer ? t(`cal.status.${answer}`) : '', byMail, time === 'free' || time === 'unknown' ? t(TIME[time]) : ''].filter(Boolean).join(' · ')
  }
  const hindrance = (guest: Guest): NonNullable<Marks> => {
    const time = times.get(guest.email)
    if (time !== 'busy' && time !== 'maybe') return []
    const [label, signal] = HINDERED[time]
    return [{ kind: 'chip', label: t(label), signal }]
  }
  const marks = (guest: Guest): Marks => [
    ...(guest.optional ? [{ kind: 'text' as const, text: t('cal.guests.optional'), tone: 'muted' as const }] : []),
    ...hindrance(guest),
  ]
  return (
    <Stack gap={2}>
      <Invite guests={[]} unclear={[]} taken={guests.length} isAsked={isAsked} onChange={(added) => added.length > 0 && set({ guests: [...guests, ...added.filter(({ email }) => !isAsked(email))] })} />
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
                leading={[guest.isGroup ? { kind: 'sign', icon: 'people' } : { kind: 'avatar', name, size: 'small' }]}
                trailing={marks(guest)}
                actions={[...(guest.isGroup ? [] : [{ id: 'optional', icon: 'user' as const, label: t(guest.optional ? 'cal.guests.makeRequired' : 'cal.guests.makeOptional', { name }), pressed: guest.optional === true }]), ...(isSelf ? [] : [{ id: 'remove', icon: 'close' as const, label: t('cal.guests.remove', { name }) }])]}
                onAction={(id) => (id === 'remove' ? set({ guests: without(guests, guest.email) }) : replace(guest.email, { ...guest, optional: !guest.optional }))}
              />
            )
          })}
        </List>
      ) : null}
      {guests.length > 0 && !draft.allDay ? <Better help={help} /> : null}
      {guests.length > 0 && !draft.isAsGuest ? <Rights draft={draft} set={set} /> : null}
    </Stack>
  )
}
