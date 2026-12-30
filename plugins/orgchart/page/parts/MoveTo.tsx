import { Checkbox, DateField, Dialog, Stack, Text, useFormat, useState, useT } from '@a-cloud/ui'
import { isBelow, type Chart, type Seat } from '../shared/chart.ts'
import type { Moves } from '../shared/moves.ts'
import { mayLead, type Frame } from '../shared/types.ts'
import { SeatField } from './SeatField.tsx'

type Props = { seat: Seat; chart: Chart; frame: Frame; moves: Moves; onClose: () => void }

export function MoveTo({ seat, chart, frame, moves, onClose }: Props) {
  const t = useT()
  const { fill, many } = useFormat()
  const [lead, setLead] = useState(0)
  const [day, setDay] = useState('')
  const [isTop, setTop] = useState(false)
  const now = chart.byId.get(seat.id) ?? seat
  const save = async () => {
    onClose()
    await moves.move(seat.id, isTop ? 0 : lead, day)
  }
  return (
    <Dialog title={fill('move.title', { name: now.label })} open onClose={onClose} confirm={{ label: t('move'), disabled: !isTop && lead === 0 }} onConfirm={() => void save()}>
      <Stack gap={3}>
        {now.lead ? <Text tone="muted">{fill('move.now', { lead: now.lead.label })}</Text> : null}
        {isTop ? null : <SeatField label={t('lead.new')} chart={chart} value={lead} autoFocus onChange={setLead} without={(one) => isBelow(one, now) || one.id === now.lead?.id || !mayLead(frame, one)} />}
        {frame.may_edit && now.lead ? <Checkbox label={t('move.top')} checked={isTop} onChange={setTop} /> : null}
        <DateField label={t('later')} value={day} min={frame.today} onChange={setDay} />
        {now.below > 0 ? <Text tone="muted" size="small">{many('move.with', now.below)}</Text> : null}
      </Stack>
    </Dialog>
  )
}
