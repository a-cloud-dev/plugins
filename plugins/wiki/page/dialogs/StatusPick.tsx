import { Button, Dialog, Row, Select, Stack, StatusChip, TextField, ToggleChip, useEffect, useState, useT } from '@a-cloud/ui'
import { useAsk, type Act } from '../shared/act.ts'
import { COLOURS, READY, signalOf, statusLabel } from '../shared/status.ts'
import type { Status } from '../shared/types.ts'

type Props = { page: { id: number; status: Status | null }; space: string; act: Act; onClose: () => void }

export function StatusPick({ page, space, act, onClose }: Props) {
  const t = useT()
  const { ask } = useAsk()
  const [known, setKnown] = useState<Status[]>([])
  const own = page.status && !page.status.text.startsWith(':') ? page.status : null
  const [text, setText] = useState(own?.text ?? '')
  const [colour, setColour] = useState(own?.colour ?? 'blue')
  useEffect(() => void ask<Status[]>(`/spaces/${space}/statuses`, []).then(setKnown), [space])
  const save = async (status: Status) => {
    if (await act.run('put', `/pages/${page.id}/status`, status)) onClose()
  }
  return (
    <Dialog title={t('status.title')} open onClose={onClose}>
      <Stack gap={3}>
        <Row gap={1} wrap>
          {[...READY, ...known].map((one) => (
            <ToggleChip key={one.text} label={statusLabel(t, one)} pressed={one.text === page.status?.text} onChange={(on) => void save(on ? one : { text: '', colour: '' })} />
          ))}
        </Row>
        <Row gap={2} wrap>
          <TextField label={t('status.own')} value={text} maxLength={24} onChange={setText} />
          <Select label={t('status.colour')} value={colour} onChange={setColour} options={COLOURS.map((value) => ({ value, label: t(`status.colour.${value}`) }))} />
        </Row>
        {text.trim() === '' ? null : (
          <Row>
            <StatusChip label={text.trim()} signal={signalOf({ text, colour })} />
          </Row>
        )}
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" disabled={act.busy || text.trim() === ''} onPress={() => void save({ text: text.trim(), colour })}>
            {t('save')}
          </Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
