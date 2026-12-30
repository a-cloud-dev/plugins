import { Button, Row, Stack, Surface, Text, useT } from '@a-cloud/ui'
import type { MailData, Paper } from '../../surface/mail/types.ts'
import { addressOf, many } from '../shared/format.ts'
import type { Attached, Message } from '../shared/types.ts'
import { keyed, numbered } from '../state/paper.ts'

export type Printing = { paper: Paper; files: Attached[] }
type Props = { body: NonNullable<Message['body']>; printing: Printing | null; marked: string[]; onKey: (key: string) => void; onWrite: (address: string) => void; onOriginal: () => void; onPrinted: () => void }

export function Content({ body, printing, marked, onKey, onWrite, onOriginal, onPrinted }: Props) {
  const t = useT()
  const inside = body.files.filter((file) => file.inside)
  const data: MailData = {
    blocks: body.blocks,
    pictures: numbered(inside),
    quoted: t('quoted'),
    marked,
    ...(printing ? { paper: printing.paper } : {}),
  }
  const heard = (type: string, sent: unknown) => {
    if (type === 'key') return onKey(String(sent))
    if (type === 'printed') return onPrinted()
    if (type === 'write') onWrite(addressOf(String(sent)))
  }
  const files = keyed([...inside, ...(printing?.files ?? [])])
  return (
    <Stack gap={2}>
      <Surface name="mail" label={t('mail.text')} data={data} files={files} height="content" onMessage={({ type, data: sent }) => heard(type, sent)} />
      {body.hidden > 0 ? <Text tone="muted" size="small">{many(t, 'pictures', body.hidden)}</Text> : null}
      {body.cut ? (
        <Row gap={2}>
          <Text tone="muted" size="small">{t('mail.cut')}</Text>
          <Button variant="text" onPress={onOriginal}>{t('original')}</Button>
        </Row>
      ) : null}
    </Stack>
  )
}
