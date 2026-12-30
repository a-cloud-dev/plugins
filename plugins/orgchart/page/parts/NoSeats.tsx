import { Button, Empty, Row, useT, useVisit } from '@a-cloud/ui'
import type { Frame } from '../shared/types.ts'

export function NoSeats({ frame, onAdd }: { frame: Frame; onAdd: () => void }) {
  const t = useT()
  const visit = useVisit()
  return (
    <Empty icon="people" title={t('empty.title')} body={t(frame.may_edit ? 'empty.body' : 'empty.wait')}>
      {frame.may_edit ? (
        <Row gap={2} wrap>
          <Button variant="filled" onPress={onAdd}>
            {t('seat.first')}
          </Button>
          <Button onPress={() => void visit('get', `/c/${frame.id}/import`)}>{t('nav.exchange')}</Button>
        </Row>
      ) : null}
    </Empty>
  )
}
