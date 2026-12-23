import { Button, FileField, List, ListItem, RichText, Row, Select, Stack, Text, TextField, useT, type Doc } from '@a-cloud/ui'
import { size } from '../shared/format.ts'
import type { Frame, Kept } from '../shared/types.ts'
import type { Compose } from '../state/useCompose.ts'
import { hasSubject, type Writing } from '../state/writing.ts'
import { Recipients } from './Recipients.tsx'

function Files({ files, onDrop }: { files: Kept[]; onDrop: (file: Kept) => void }) {
  const t = useT()
  if (files.length === 0) return null
  return (
    <List label={t('attachments')}>
      {files.map((file) => (
        <ListItem key={`${file.message}-${file.index}`} title={file.name} description={size(t, file.size)} leading={[{ kind: 'icon', icon: 'paperclip', label: t('attachments') }]} actions={[{ id: 'drop', icon: 'close', label: t('file.drop') }]} onAction={() => onDrop(file)} />
      ))}
    </List>
  )
}

export function Heads({ frame, compose, writing }: { frame: Frame; compose: Compose; writing: Writing }) {
  const t = useT()
  const isNamed = hasSubject(writing)
  return (
    <Stack gap={2}>
      {frame.identities.length > 1 && isNamed ? <Select label={t('from')} value={writing.from} options={frame.identities.map((one) => ({ value: one.address, label: one.name ? `${one.name} <${one.address}>` : one.address }))} onChange={(from) => compose.set({ from })} /> : null}
      <Row gap={0}>
        <Recipients label={t('to')} value={writing.to} autoFocus={writing.title !== 'reply' && writing.title !== 'draft'} onChange={(to) => compose.set({ to })} />
        {writing.copies ? null : <Button variant="text" onPress={() => compose.set({ copies: true })}>Cc</Button>}
        {writing.blind ? null : <Button variant="text" onPress={() => compose.set({ blind: true })}>Bcc</Button>}
      </Row>
      {writing.copies ? <Recipients label="Cc" value={writing.cc} onChange={(cc) => compose.set({ cc })} /> : null}
      {writing.blind ? <Recipients label="Bcc" value={writing.bcc} onChange={(bcc) => compose.set({ bcc })} /> : null}
      {isNamed ? <TextField label={t('subject')} value={writing.subject} maxLength={500} onChange={(subject) => compose.set({ subject })} /> : null}
    </Stack>
  )
}

export function Words({ compose, writing }: { compose: Compose; writing: Writing }) {
  const t = useT()
  const type = (body: Doc | null) => (body ? compose.setBody(body) : undefined)
  return (
    <>
      <RichText key={compose.version} label={t('message')} value={writing.body} placeholder={t('message.write')} autoFocus={writing.title === 'reply'} onChange={type} onSave={type} />
      {writing.quote.forward ? <Text tone="muted" size="small">{t('quote.forward')}</Text> : null}
      <Files files={writing.kept} onDrop={(file) => compose.set({ kept: writing.kept.filter((one) => one !== file) })} />
    </>
  )
}

export function Attach({ compose }: { compose: Compose }) {
  return <FileField key={`files-${compose.version}-${compose.uploads}`} label="" multiple onChange={(files) => compose.attach(files)} />
}
