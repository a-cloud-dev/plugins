import { SendIcon } from 'lucide-react'
import { useState } from 'react'
import { IconButton } from '@/ui/Button'
import { TextField } from '@/ui/Fields'
import { SegmentedControl } from '@/ui/SegmentedControl'
import { isMe } from '../engine/identity'
import type { Participant, ParticipationStatus } from '../engine/model'
import { useEnv } from '../state/env'
import { isMailAddress } from '../state/named'

const LONGEST_NOTE = 500
const RSVP = [
  ['accepted', 'cal.rsvp.yes'],
  ['tentative', 'cal.rsvp.maybe'],
  ['declined', 'cal.rsvp.no'],
] as const

type Props = {
  status: ParticipationStatus
  participants: readonly Participant[]
  onRsvp: (status: ParticipationStatus, note: string) => void
}

export function Answer({ status, participants, onRsvp }: Props) {
  const { t, myAddresses, myMail } = useEnv()
  const said = participants.find((one) => isMe(myAddresses, one.email) && !one.roles.includes('owner'))?.note ?? ''
  const [note, setNote] = useState(said)
  const canNote = participants.some((one) => one.roles.includes('owner') && (myMail !== null || !isMailAddress(one.email)))
  const isUnsent = status !== 'needs-action' && note.trim() !== said
  const send = () => isUnsent && onRsvp(status, note.trim())
  return (
    <div className="flex flex-col gap-3 border-t border-border px-4 py-3">
      <div className="flex items-center gap-3">
        <span className="flex-1 text-sm text-muted-foreground">{t('cal.rsvp')}</span>
        <SegmentedControl
          label={t('cal.rsvp')}
          value={status}
          items={RSVP.map(([id, label]) => ({ id, label: t(label) }))}
          onChange={(id) => {
            const next = RSVP.find(([known]) => known === id)
            if (next) onRsvp(next[0], canNote ? note.trim() : '')
          }}
        />
      </div>
      {canNote ? (
        <TextField
          label={t('cal.rsvp.note')}
          value={note}
          maxLength={LONGEST_NOTE}
          onChange={(event) => setNote(event.target.value)}
          onKeyDown={(event) => event.key === 'Enter' && send()}
          trailing={isUnsent ? <IconButton small icon={SendIcon} label={t('cal.rsvp.send')} onClick={send} /> : null}
        />
      ) : null}
    </div>
  )
}
