import { Button, DateField, Form, Row, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { asDay, withDay } from '../shared/clock.ts'

export function PostDay({ page, posted, act, onClose }: { page: number; posted: string; act: Act; onClose: () => void }) {
  const t = useT()
  const [day, setDay] = useState(asDay(new Date(posted)))
  const at = withDay(posted, day)
  const save = async () => {
    if (at !== null && (await act.run('put', `/pages/${page}/posted`, { at }, t('saved')))) onClose()
  }
  return (
    <Form onSubmit={() => void save()}>
      <Row gap={2} align="end" wrap>
        <DateField label={t('blog.day')} value={day} onChange={setDay} />
        <Button onPress={onClose}>{t('cancel')}</Button>
        <Button type="submit" variant="filled" disabled={act.busy || at === null}>
          {t('save')}
        </Button>
      </Row>
    </Form>
  )
}
