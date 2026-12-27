import { Button, List, ListItem, Row, Stack, Text } from '@a-cloud/ui'
import { isMe } from '@/app/engine/identity'
import type { ParticipationStatus, Proposed } from '@/app/engine/model'
import type { Occurrence } from '@/app/engine/occurrence'
import { useEnv } from '@/app/state/env'
import { isStanding } from '@/app/state/proposal'
import { proposedText } from './Propose.tsx'

const REPLIES = [
  ['accepted', 'cal.replies.accepted'],
  ['tentative', 'cal.replies.tentative'],
  ['declined', 'cal.replies.declined'],
  ['needs-action', 'cal.replies.pending'],
] as const

export function Guests({ occurrence, onAccept }: { occurrence: Occurrence; onAccept: ((proposed: Proposed) => void) | null }) {
  const env = useEnv()
  const { t, myAddresses } = env
  const guests = Object.values(occurrence.fields.participants)
  const count = (status: ParticipationStatus) => guests.filter((guest) => !guest.roles.includes('owner') && guest.participationStatus === status).length
  const isMine = guests.some((guest) => guest.roles.includes('owner') && isMe(myAddresses, guest.email))
  const summary = REPLIES.filter(([status]) => count(status) > 0).map(([status, key]) => t(key, { n: count(status) }))
  return (
    <Stack gap={1}>
      {isMine && guests.length > 1 ? <Text tone="muted" size="small">{summary.join(', ')}</Text> : null}
      <List label={t('cal.guests')}>
        {guests.map((guest) => {
          const proposed = guest.proposed && !isStanding(guest.proposed, occurrence) ? guest.proposed : null
          const role = guest.roles.includes('owner') ? t('cal.organizer') : guest.roles.includes('optional') ? t('cal.guests.optional') : ''
          const status = t(`cal.status.${guest.participationStatus}`)
          const told = [guest.note ?? '', proposed ? t('cal.propose.theirs', { when: proposedText(proposed, env, occurrence.allDay) }) : ''].filter(Boolean).join(' · ')
          return (
            <ListItem
              key={guest.email}
              title={guest.name || guest.email}
              leading={[{ kind: 'avatar', name: (guest.name || guest.email).slice(0, 100), size: 'small' }]}
              oneLine
              trailing={[{ kind: 'text', text: role ? `${role} · ${status}` : status, tone: 'muted' }]}
              {...(told
                ? {
                    below: (
                      <Stack gap={2}>
                        <Text tone="muted" size="small">{told}</Text>
                        {proposed && onAccept ? <Row><Button onPress={() => onAccept(proposed)}>{t('cal.propose.accept')}</Button></Row> : null}
                      </Stack>
                    ),
                  }
                : {})}
            />
          )
        })}
      </List>
      {occurrence.fields.guestsMaySee ? null : <Text tone="muted" size="small">{t(isMine ? 'cal.guests.hiddenMine' : 'cal.guests.hidden')}</Text>}
    </Stack>
  )
}
