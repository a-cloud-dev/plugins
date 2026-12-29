import { Button, Dialog, Row, Stack, Text, useFormat, useState, useT } from '@a-cloud/ui'
import { LabelField } from '../shared/LabelField.tsx'
import type { Several } from '../shared/several.ts'

type Props = { count: number; space: string; several: Several; onClose: () => void }

export function LabelPages({ count, space, several, onClose }: Props) {
  const t = useT()
  const { fill } = useFormat()
  const [labels, setLabels] = useState<string[]>([])
  const button = (action: 'label' | 'unlabel') => (
    <Button variant={action === 'label' ? 'filled' : undefined} disabled={several.busy || labels.length === 0} onPress={() => void several.change({ action, labels })}>
      {t(`several.${action}`)}
    </Button>
  )
  return (
    <Dialog title={count === 1 ? t('labels') : fill('several.labels', { n: count })} open onClose={onClose}>
      <Stack gap={3}>
        <LabelField space={space} values={labels} onChange={setLabels} />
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
