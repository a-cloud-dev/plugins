import { Button, Dialog, Row, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'

type Props = { pages: string[]; act: Act; onClose: () => void }

export function LabelPages({ pages, act, onClose }: Props) {
  const t = useT()
  const [text, setText] = useState('')
  const labels = text.split(',').map((label) => label.trim()).filter(Boolean)
  const send = async (action: 'label' | 'unlabel') => {
    if (await act.run('post', '/several', { pages: pages.map(Number), action, labels }, t('several.done'))) onClose()
  }
  const button = (action: 'label' | 'unlabel') => (
    <Button variant={action === 'label' ? 'filled' : undefined} disabled={act.busy || labels.length === 0} onPress={() => void send(action)}>
      {t(`several.${action}`)}
    </Button>
  )
  return (
    <Dialog title={fill(t('several.labels'), { n: pages.length })} open onClose={onClose}>
      <Stack gap={3}>
        <TextField label={t('labels')} hint={t('several.labels.hint')} value={text} maxLength={400} onChange={setText} />
        {act.message === '' ? null : <Text tone="danger">{act.message}</Text>}
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          {button('unlabel')}
          {button('label')}
        </Row>
      </Stack>
    </Dialog>
  )
}
