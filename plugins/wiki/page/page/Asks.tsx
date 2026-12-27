import { Button, Callout, Row, Stack, Text, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import type { AskRow } from '../shared/types.ts'

export function Asks({ asks, act }: { asks: AskRow[]; act: Act }) {
  const t = useT()
  return asks.map((ask) => {
    const answer = (on: boolean) => void act.run('put', `/requests/${ask.id}`, { on })
    return (
      <Callout key={ask.id} tone="info" title={fill(t('ask.wants'), { name: ask.person })}>
        <Stack gap={2}>
          {ask.words === '' ? null : <Text>{ask.words}</Text>}
          {ask.space === null ? null : <Text tone="muted">{fill(t('ask.opens.space'), { title: ask.space })}</Text>}
          {ask.pages.map((title, at) => (
            <Text key={at} tone="muted">
              {fill(t('ask.opens.page'), { title: title || t('untitled') })}
            </Text>
          ))}
          <Row gap={2}>
            <Button disabled={act.busy} onPress={() => answer(true)}>
              {t('ask.allow')}
            </Button>
            <Button variant="text" disabled={act.busy} onPress={() => answer(false)}>
              {t('ask.decline')}
            </Button>
          </Row>
        </Stack>
      </Callout>
    )
  })
}
