import { Button, Row, Stack, Text, TextField, ToggleChip, useState } from '@a-cloud/ui'
import { isMe } from '@/app/engine/identity'
import type { Said } from '@/app/engine/model'
import type { Occurrence } from '@/app/engine/occurrence'
import { useEnv } from '@/app/state/env'
import { isMailAddress } from '@/app/state/named'

const LONGEST_NOTE = 500
const RSVP = [
  ['accepted', 'cal.rsvp.yes'],
  ['tentative', 'cal.rsvp.maybe'],
  ['declined', 'cal.rsvp.no'],
] as const

export function Answers({ occurrence, onAnswer }: { occurrence: Occurrence; onAnswer: (said: Said) => void }) {
  const { t, myAddresses, myMail } = useEnv()
  const people = Object.values(occurrence.fields.participants)
  const mine = people.find((one) => isMe(myAddresses, one.email) && !one.roles.includes('owner'))
  const said = mine?.note ?? ''
  const [note, setNote] = useState(said)
  const status = occurrence.myStatus ?? 'needs-action'
  const canNote = people.some((one) => one.roles.includes('owner') && (myMail !== null || !isMailAddress(one.email)))
  const isUnsent = status !== 'needs-action' && note.trim() !== said
  const proposed = mine?.proposed ?? null
  return (
    <Stack gap={2}>
      <Row gap={2} align="between">
        <Text tone="muted">{t('cal.rsvp')}</Text>
        <Row gap={1}>
          {RSVP.map(([id, label]) => (
            <ToggleChip key={id} label={t(label)} pressed={status === id} onChange={() => onAnswer({ status: id, note: canNote ? note.trim() : '', proposed: id === 'accepted' ? null : proposed })} />
          ))}
        </Row>
      </Row>
      {canNote && status !== 'needs-action' ? <TextField label={t('cal.rsvp.note')} value={note} maxLength={LONGEST_NOTE} onChange={setNote} /> : null}
      {isUnsent ? <Row align="end"><Button onPress={() => onAnswer({ status, note: note.trim(), proposed })}>{t('cal.rsvp.send')}</Button></Row> : null}
    </Stack>
  )
}
