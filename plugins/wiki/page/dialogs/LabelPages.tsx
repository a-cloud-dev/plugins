import { Button, Dialog, Row, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import { fill } from '../shared/format.ts'
import type { Several } from '../shared/several.ts'

type Props = { count: number; several: Several; onClose: () => void }

export function LabelPages({ count, several, onClose }: Props) {
  const t = useT()
  const [text, setText] = useState('')
  const labels = text.split(',').map((label) => label.trim()).filter(Boolean)
  const button = (action: 'label' | 'unlabel') => (
    <Button variant={action === 'label' ? 'filled' : undefined} disabled={several.busy || labels.length === 0} onPress={() => void several.change({ action, labels })}>
      {t(`several.${action}`)}
    </Button>
  )
  return (
    <Dialog title={count === 1 ? t('labels') : fill(t('several.labels'), { n: count })} open onClose={onClose}>
      <Stack gap={3}>
        <TextField label={t('labels')} hint={t('several.labels.hint')} value={text} maxLength={400} onChange={setText} />
        {several.failure === '' ? null : <Text tone="danger">{several.failure}</Text>}
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          {button('unlabel')}
          {button('label')}
        </Row>
      </Stack>
    </Dialog>
  )
}
