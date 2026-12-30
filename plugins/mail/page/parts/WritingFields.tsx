import { Attachments, Button, FileField, RichText, Row, Select, Stack, Text, TextField, useState, useT, type Doc } from '@a-cloud/ui'
import { MOST_FILES, addressTitle, fileTitle, fill, portions } from '../shared/format.ts'
import { groupOf, isAddress, titleOf } from '../shared/people.ts'
import type { Contact, Frame, Kept } from '../shared/types.ts'
import type { Compose } from '../state/useCompose.ts'
import { hasSubject, missing, type Writing } from '../state/writing.ts'
import { Recipients } from './Recipients.tsx'

const idOf = (file: Kept) => `${file.message}-${file.index}`

function Files({ files, onDrop }: { files: Kept[]; onDrop: (file: Kept) => void }) {
  const t = useT()
  const drop = (id: string) => {
    const file = files.find((one) => idOf(one) === id)
    if (file) onDrop(file)
  }
  return (
    <>
      {portions(files, MOST_FILES).map((some, at) => (
        <Attachments key={at} as="rows" label={t('attachments')} files={some.map((file) => ({ id: idOf(file), name: fileTitle(file.name) || t('file.unnamed'), size: file.size }))} onRemove={drop} />
      ))}
    </>
  )
}

const senderOf = ({ name, address }: Contact) => (name ? `${name} <${addressTitle(address)}>` : addressTitle(address))

export function Sender({ frame, writing }: { frame: Frame; writing: Writing }) {
  const t = useT()
  const sender = frame.identities.find((one) => one.address === writing.from) ?? { name: '', address: writing.from }
  return <Text tone="muted" size="small">{`${t('from')} ${senderOf(sender)}`}</Text>
}

export function Heads({ frame, compose, writing, isRefused }: { frame: Frame; compose: Compose; writing: Writing; isRefused: boolean }) {
  const t = useT()
  const [first] = useState(missing(writing))
  const isNamed = hasSubject(writing)
  const isEmpty = writing.to.length + writing.cc.length + writing.bcc.length === 0
  const faultOf = (people: Contact[]) => {
    const wrong = isRefused ? people.find((one) => !isAddress(one.address)) : undefined
    return wrong ? fill(t(groupOf(wrong) === '' ? 'recipient.wrong' : 'recipient.adding'), { address: titleOf(wrong) }) : undefined
  }
  const fault = isRefused && isEmpty ? t('recipient.missing') : faultOf(writing.to)
  return (
    <Stack gap={2}>
      {frame.identities.length > 1 ? <Select label={t('from')} value={writing.from} options={frame.identities.map((one) => ({ value: one.address, label: senderOf(one) }))} onChange={(from) => compose.set({ from })} /> : <Sender frame={frame} writing={writing} />}
      <Row gap={0} cross={fault ? 'start' : 'center'}>
        <Recipients frame={frame} label={t('to')} value={writing.to} error={fault} autoFocus={first === 'to'} onChange={(to) => compose.set({ to })} />
        {writing.blind ? null : <Button variant="text" onPress={() => compose.show({ copies: true, blind: true })}>{writing.copies ? 'Bcc' : 'Cc/Bcc'}</Button>}
      </Row>
      {writing.copies ? <Recipients frame={frame} label="Cc" value={writing.cc} error={faultOf(writing.cc)} autoFocus={writing.cc.length === 0} onChange={(cc) => compose.set({ cc })} /> : null}
      {writing.blind ? <Recipients frame={frame} label="Bcc" value={writing.bcc} error={faultOf(writing.bcc)} autoFocus={writing.cc.length > 0 && writing.bcc.length === 0} onChange={(bcc) => compose.set({ bcc })} /> : null}
      {isNamed ? <TextField variant="line" label={t('subject')} value={writing.subject} maxLength={500} autoFocus={first === 'subject'} onChange={(subject) => compose.set({ subject })} /> : null}
    </Stack>
  )
}

export function Words({ compose, writing }: { compose: Compose; writing: Writing }) {
  const t = useT()
  const [first] = useState(missing(writing))
  const type = (body: Doc | null) => (body ? compose.setBody(body) : undefined)
  return (
    <>
      <RichText key={compose.version} tools="below" label={t('message')} value={writing.body} placeholder={t('message.write')} autoFocus={first === 'text'} onChange={type} onSave={type} />
      {writing.quote.forward ? <Text tone="muted" size="small">{t('quote.forward')}</Text> : null}
      <Files files={writing.kept} onDrop={(file) => compose.set({ kept: writing.kept.filter((one) => one !== file) })} />
    </>
  )
}

export function Attach({ compose }: { compose: Compose }) {
  const t = useT()
  return <FileField key={`files-${compose.version}-${compose.uploads}`} label={t('attach')} multiple onChange={(files) => compose.attach(files)} />
}
