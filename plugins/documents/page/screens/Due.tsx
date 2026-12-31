import { Button, DateField, Dialog, Row as Line, Select, Stack, StatusChip, Text, useState, useT } from '@a-cloud/ui'
import type { Due, Row } from '../generated.ts'
import { AHEAD, useDue } from './dues.ts'
import type { Browsing } from './useShelf.ts'

const NEVER = ''

export function DueSetting({ ids, start, browsing, onClose }: { ids: number[]; start?: Due; browsing: Browsing; onClose: () => void }) {
  const t = useT()
  const { aheadOf } = useDue()
  const [day, setDay] = useState(start?.day ?? '')
  const [ahead, setAhead] = useState(start ? String(start.ahead ?? NEVER) : '1')
  const days = [...new Set([...AHEAD, ...(ahead === NEVER ? [] : [Number(ahead)])])].sort((one, other) => one - other)
  const set = async () => {
    if (await browsing.change('/deadlines', ids, { day, ahead: ahead === NEVER ? null : Number(ahead), done: false })) onClose()
  }
  return (
    <Dialog title={t(start ? 'due.change' : 'due.set')} open onClose={onClose} confirm={{ label: t('save'), disabled: day === '' }} onConfirm={() => void set()}>
      <Stack gap={3}>
        <DateField label={t('due')} value={day} onChange={setDay} autoFocus />
        <Select label={t('due.remind')} value={ahead} options={[...days.map((one) => ({ value: String(one), label: aheadOf(one) })), { value: NEVER, label: t('due.never') }]} onChange={setAhead} />
        {ahead === NEVER ? null : <Text tone="muted" size="small">{t('due.text')}</Text>}
      </Stack>
    </Dialog>
  )
}

export function DueOf({ row, browsing, onChange }: { row: Row; browsing: Browsing; onChange: () => void }) {
  const t = useT()
  const { signalOf, saidOf } = useDue()
  const { due } = row
  if (due === null) return null
  const set = (change: Partial<Due>) => void browsing.change('/deadlines', [row.id], { ...due, ...change })
  return (
    <Line gap={2} wrap>
      <StatusChip label={saidOf(due)} signal={signalOf(due)} />
      <Button onPress={() => set({ done: !due.done })}>{t(due.done ? 'due.reopen' : 'due.finish')}</Button>
      <Button variant="text" onPress={onChange}>{t('change')}</Button>
      <Button variant="text" onPress={() => set({ day: '' })}>{t('remove')}</Button>
    </Line>
  )
}
