import { Button, Row, Stack, Surface, Text, useT } from '@a-cloud/ui'
import type { MailData } from '../../surface/mail/types.ts'
import { addressOf, many } from '../shared/format.ts'
import type { Attached, Body } from '../shared/types.ts'

type Props = { body: Body; marked: string[]; onKey: (key: string) => void; onWrite: (address: string) => void; onOriginal: () => void }

const pictureOf = (file: Attached) => `${file.key}-picture`

export function Content({ body, marked, onKey, onWrite, onOriginal }: Props) {
  const t = useT()
  const inside = body.files.filter((file) => file.inside)
  const data: MailData = {
    blocks: body.blocks,
    pictures: Object.fromEntries(inside.map((file) => [String(file.index + 1), pictureOf(file)])),
    quoted: t('quoted'),
    marked,
  }
  const heard = (type: string, sent: unknown) => {
    if (type === 'key') return onKey(String(sent))
    if (type === 'write') onWrite(addressOf(String(sent)))
  }
  const files = Object.fromEntries(inside.filter((file) => file.ready).map((file) => [pictureOf(file), pictureOf(file)]))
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
