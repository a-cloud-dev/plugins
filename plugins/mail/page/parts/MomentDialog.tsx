import { Button, DateField, Dialog, Form, Row, Select, Text, useState, useT } from '@a-cloud/ui'
import { soon } from '../shared/format.ts'
import { asDay, joined, TIMES } from '../shared/moments.ts'

type Props = { title: string; done: string; onChoose: (at: Date) => void; onClose: () => void }

export function MomentDialog({ title, done, onChoose, onClose }: Props) {
  const t = useT()
  const [day, setDay] = useState(() => asDay(new Date(Date.now() + 86_400_000)))
  const [time, setTime] = useState('08:00')
  const at = joined(day, time)
  const isAhead = at !== null && at.getTime() > Date.now()
  return (
    <Dialog title={title} open onClose={onClose}>
      <Form onSubmit={() => (isAhead ? onChoose(at) : undefined)}>
        <DateField label={t('day')} value={day} min={asDay(new Date())} onChange={setDay} />
        <Select label={t('time')} value={time} options={TIMES.map((one) => ({ value: one, label: one }))} onChange={setTime} />
        <Text tone="muted">{isAhead ? soon(t, at.toISOString()) : t('when.past')}</Text>
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" type="submit" disabled={!isAhead}>{done}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
