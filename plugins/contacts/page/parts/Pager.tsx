import { Button, Row, Text, useT, useVisit } from '@a-cloud/ui'
import { fill } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'

export function Pager({ path, events }: { path: string; events: { page: number; pages: number } }) {
  const t = useT()
  const visit = useVisit()
  const { page, pages } = events
  if (pages < 2) return null
  const go = (to: number) => () => void visit('get', withQuery(path, { page: to }))
  return (
    <Row gap={2} align="between">
      <Button disabled={page === 0} onPress={go(page - 1)}>
        {t('previous')}
      </Button>
      <Text tone="muted">{fill(t('page.of'), { page: page + 1, pages })}</Text>
      <Button disabled={page + 1 >= pages} onPress={go(page + 1)}>
        {t('next')}
      </Button>
    </Row>
  )
}
