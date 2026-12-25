import { Button, Row, Stack, Surface, Text, useState, useT } from '@a-cloud/ui'
import type { Block, MailData } from '../../surface/mail/types.ts'
import { many } from '../shared/format.ts'
import type { Attached, Body } from '../shared/types.ts'

type Props = { body: Body; marked: string[]; withFiles: boolean; onKey: (key: string) => void; onWrite: (address: string) => void; onOriginal: () => void }

const LOWEST = 80
const HIGHEST = 4000
const LINE = 21
const pictureOf = (file: Attached) => `${file.key}-picture`

function addressOf(link: string): string {
  const [address = ''] = link.slice('mailto:'.length).split('?')
  try {
    return decodeURIComponent(address)
  } catch {
    return address
  }
}

const linesOf = (block: Block) => (block.spans ?? []).reduce((all, span) => all + span.text.split('\n').length - 1, 1)
const guess = (blocks: Block[]) => blocks.reduce((all, block) => all + linesOf(block), 0) * LINE

export function Content({ body, marked, withFiles, onKey, onWrite, onOriginal }: Props) {
  const t = useT()
  const [height, setHeight] = useState(0)
  const inside = body.files.filter((file) => file.inside)
  const data: MailData = {
    blocks: body.blocks,
    pictures: Object.fromEntries(inside.map((file) => [String(file.index + 1), pictureOf(file)])),
    quoted: t('quoted'),
    marked,
  }
  const heard = (type: string, sent: unknown) => {
    if (type === 'height') return setHeight(Number(sent))
    if (type === 'key') return onKey(String(sent))
    if (type === 'write') onWrite(addressOf(String(sent)))
  }
  const files = withFiles ? Object.fromEntries(inside.map((file) => [pictureOf(file), pictureOf(file)])) : {}
  return (
    <Stack gap={2}>
      <Surface name="mail" label={t('mail.text')} data={data} files={files} height={Math.min(HIGHEST, Math.max(LOWEST, height || guess(body.blocks)))} onMessage={({ type, data: sent }) => heard(type, sent)} />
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
