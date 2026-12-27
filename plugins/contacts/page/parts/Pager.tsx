import { Button, Row, Text, useNarrow, useT } from '@a-cloud/ui'
import { fill } from '../shared/format.ts'

type Props = { events: { page: number; pages: number }; onGo: (page: number) => void }

export function Pager({ events, onGo }: Props) {
  const t = useT()
  const isPhone = useNarrow()
  const { page, pages } = events
  if (pages < 2) return null
  return (
    <Row gap={2} align={isPhone ? 'start' : 'between'}>
      <Button disabled={page === 0} onPress={() => onGo(page - 1)}>
        {t('previous')}
      </Button>
      <Text tone="muted">{fill(t('page.of'), { page: page + 1, pages })}</Text>
      <Button disabled={page + 1 >= pages} onPress={() => onGo(page + 1)}>
        {t('next')}
      </Button>
    </Row>
  )
}
