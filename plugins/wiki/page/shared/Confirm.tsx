import { Button, Row, Stack, Text, useT } from '@a-cloud/ui'

type Props = { question: string; action: string; busy?: boolean; harmless?: boolean; onConfirm: () => void; onCancel: () => void }

export function Confirm({ question, action, busy, harmless = false, onConfirm, onCancel }: Props) {
  const t = useT()
  return (
    <Stack gap={2}>
      <Text>{question}</Text>
      <Row gap={2}>
        <Button onPress={onCancel}>{t('cancel')}</Button>
        <Button variant={harmless ? 'filled' : 'danger'} disabled={busy} onPress={onConfirm}>
          {action}
        </Button>
      </Row>
    </Stack>
  )
}
