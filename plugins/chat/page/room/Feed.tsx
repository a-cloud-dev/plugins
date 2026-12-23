import { Row, Stack, Tag, Text, useT } from '@a-cloud/ui'
import type { MessageView } from '../generated.ts'
import { dayOf } from '../shared/clock.ts'
import { isSaid, linesOf } from '../shared/feed.ts'
import { Happened, Message, type Doing } from './Message.tsx'

export function Feed({ messages, freshFrom, at, doing }: { messages: MessageView[]; freshFrom: string | null; at?: string | null; doing: Doing }) {
  const t = useT()
  return (
    <Stack gap={1}>
      {linesOf(messages, freshFrom).map((line) => (
        <Stack key={line.message.id} gap={1}>
          {line.day ? <Row gap={2}><Tag label={dayOf(line.message.at, t('locale'))} strong /></Row> : null}
          {line.fresh ? <Row gap={2}><Tag label={t('feed.fresh')} signal="red" strong /></Row> : null}
          {line.message.id === at ? <Row gap={2}><Tag label={t('feed.here')} signal="amber" /></Row> : null}
          {isSaid(line.message) ? <Message line={line} doing={doing} /> : <Happened message={line.message} />}
        </Stack>
      ))}
      {messages.length === 0 ? <Text tone="muted">{t('feed.empty')}</Text> : null}
    </Stack>
  )
}
