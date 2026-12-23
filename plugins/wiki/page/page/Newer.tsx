import { Button, Callout, Row, Text, useT } from '@a-cloud/ui'

export function Newer({ onTake, onKeep }: { onTake: () => void; onKeep: () => void }) {
  const t = useT()
  return (
    <Callout tone="warning" title={t('newer.title')}>
      <Text>{t('newer.help')}</Text>
      <Row gap={2}>
        <Button onPress={onTake}>{t('newer.take')}</Button>
        <Button variant="danger" onPress={onKeep}>
          {t('newer.keep')}
        </Button>
      </Row>
    </Callout>
  )
}
