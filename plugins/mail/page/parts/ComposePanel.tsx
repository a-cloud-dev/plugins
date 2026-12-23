import { Button, Dialog, FileField, FilePicker, Hotkey, IconButton, List, ListItem, Menu, RichText, Row, Select, SidePanel, Spacer, Stack, Text, TextField, useState, useT, type Doc } from '@a-cloud/ui'
import { get, post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { size, soon, type Texts } from '../shared/format.ts'
import { nameOf, readAll } from '../shared/people.ts'
import { departures } from '../shared/moments.ts'
import type { Frame, Kept, TemplateRow } from '../shared/types.ts'
import type { Compose } from '../state/useCompose.ts'
import { forgotFile, signed, templated, type Writing } from '../state/writing.ts'
import { MomentDialog } from './MomentDialog.tsx'
import { Recipients } from './Recipients.tsx'
import { TemplateDialog } from './TemplateDialog.tsx'

type Props = { frame: Frame; compose: Compose; teller: Teller }
type MenuItems = Parameters<typeof Menu>[0]['items']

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

const NAMED = 3
const hasSubject = (writing: Writing) => writing.renamed || writing.title === 'new' || writing.title === 'draft'

function extrasOf(t: Texts, frame: Frame, writing: Writing): MenuItems {
  return [
    ...(hasSubject(writing) ? [] : [{ id: 'subject', label: t('subject.change'), icon: 'edit' as const }]),
    ...(writing.quote.message === '' || writing.quote.forward ? [] : [{ id: 'quote', label: t('quote.include'), checked: true }]),
    { id: 'drive', label: t('file.drive'), icon: 'folder' },
    { id: 'templates', label: t('template.use'), icon: 'copy' },
    { id: 'template', label: t('template.keep'), icon: 'plus' },
    ...frame.signatures.map((one, at) => ({ id: `s${one.id}`, label: `${t('signature')}: ${one.name}`, checked: one.id === writing.signature, separator: at === 0 })),
    ...(frame.signatures.length > 0 ? [{ id: 's0', label: t('signature.none'), checked: writing.signature === 0 }] : []),
  ]
}

function Extras({ frame, compose, teller, writing }: Props & { writing: Writing }) {
  const t = useT()
  const [picking, setPicking] = useState(false)
  const [templates, setTemplates] = useState<TemplateRow[] | null>(null)
  const [saving, setSaving] = useState(false)
  const signature = frame.signatures.find((one) => one.id === writing.signature)
  const listTemplates = async () => setTemplates(templates ? null : await teller.ask<never>('get', get('/templates')))
  const items = extrasOf(t, frame, writing)
  const choose = (id: string) => {
    if (id === 'subject') return compose.set({ renamed: true })
    if (id === 'quote') return compose.set({ quote: { ...writing.quote, message: '' } })
    if (id === 'drive') return setPicking(true)
    if (id === 'templates') return void listTemplates()
    if (id === 'template') return setSaving(true)
    const next = frame.signatures.find((one) => `s${one.id}` === id)
    compose.set({ signature: next?.id ?? 0, body: signed(writing.body, signature, next) })
  }
  const use = (template: TemplateRow) => {
    compose.set({ body: templated(writing.body, template, signature), subject: writing.subject || template.subject })
    setTemplates(null)
  }
  return (
    <>
      <Menu label={t('compose.more')} icon="more" items={items} onChoose={choose} />
      {templates ? (
        <Dialog title={t('template.use')} open onClose={() => setTemplates(null)}>
          <List empty={t('template.none')}>
            {templates.map((one) => (
              <ListItem key={one.id} title={one.name} description={one.subject} onPress={() => use(one)} />
            ))}
          </List>
        </Dialog>
      ) : null}
      {saving ? <TemplateDialog start={{ name: writing.subject, subject: writing.subject, body: signed(writing.body, signature, undefined) }} teller={teller} onClose={() => setSaving(false)} onSave={(input) => teller.ask('post', post('/templates'), input)} /> : null}
      <FilePicker
        label={t('file.drive')}
        open={picking}
        kind="file"
        onChoose={({ id }) => {
          setPicking(false)
          compose.attachDrive(id)
        }}
        onClose={() => setPicking(false)}
      />
    </>
  )
}

function Sending({ compose, writing }: { compose: Compose; writing: Writing }) {
  const t = useT()
  const [asking, setAsking] = useState<'' | 'subject' | 'file' | 'moment'>('')
  const [later, setLater] = useState<Date | null>(null)
  const moments = departures(t)
  const reached = [writing.to, writing.cc, writing.bcc].some((text) => readAll(text).length > 0)
  const go = (at: Date | null, checked = false) => {
    setLater(at)
    if (!checked && forgotFile(writing, compose.fileCount())) return setAsking('file')
    if (!checked && writing.subject.trim() === '') return setAsking('subject')
    setAsking('')
    void compose.send(at)
  }
  const items: MenuItems = [...moments.map(({ id, label, at }) => ({ id, label: `${label} · ${soon(t, at.toISOString())}` })), { id: 'other', label: t('when.other'), separator: true }]
  return (
    <>
      <Button variant="filled" disabled={!reached} onPress={() => go(null)}>{t('send')}</Button>
      <Menu label={t('send.later')} icon="clock" items={items} onChoose={(id) => (id === 'other' ? setAsking('moment') : go(moments.find((one) => one.id === id)?.at ?? null))} />
      <Hotkey keys="mod+enter" label={t('send')} onPress={() => go(null)} />
      {asking === 'moment' ? <MomentDialog title={t('send.later')} done={t('send.plan')} onChoose={(at) => go(at)} onClose={() => setAsking('')} /> : null}
      {asking === 'subject' || asking === 'file' ? (
        <Dialog title={t(`ask.${asking}`)} description={t(`ask.${asking}.why`)} open onClose={() => setAsking('')}>
          <Row gap={2} align="end">
            <Button variant="text" onPress={() => setAsking('')}>{t('ask.back')}</Button>
            <Button variant="filled" onPress={() => go(later, true)}>{t('ask.send')}</Button>
          </Row>
        </Dialog>
      ) : null}
    </>
  )
}

function Heads({ frame, compose, writing }: { frame: Frame; compose: Compose; writing: Writing }) {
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

function Commands({ frame, compose, teller, writing }: Props & { writing: Writing }) {
  const t = useT()
  return (
    <>
      <Row gap={2}>
        <Sending compose={compose} writing={writing} />
        <Extras frame={frame} compose={compose} teller={teller} writing={writing} />
        <Spacer />
        <IconButton icon="trash" label={t('draft.discard')} onPress={() => void compose.discard()} />
      </Row>
      <FileField key={`files-${compose.version}-${compose.uploads}`} label="" multiple onChange={(files) => compose.attach(files)} />
    </>
  )
}

function Sheet(props: Props & { writing: Writing }) {
  const t = useT()
  const { compose, writing } = props
  const type = (body: Doc | null) => (body ? compose.setBody(body) : undefined)
  return (
    <>
      <RichText key={compose.version} label={t('message')} value={writing.body} placeholder={t('message.write')} autoFocus={writing.title === 'reply'} onChange={type} onSave={type} />
      {writing.quote.forward ? <Text tone="muted" size="small">{t('quote.forward')}</Text> : null}
      <Files files={writing.kept} onDrop={(file) => compose.set({ kept: writing.kept.filter((one) => one !== file) })} />
      <Commands {...props} />
    </>
  )
}

export function ComposePanel(props: Props) {
  const t = useT()
  const { writing, state, close } = props.compose
  if (!writing) return null
  const title = t(`compose.${writing.title}`)
  return (
    <SidePanel label={state === 'clean' ? title : `${title} · ${t(`draft.${state}`)}`} onClose={() => void close()}>
      <Heads {...props} writing={writing} />
      <Sheet {...props} writing={writing} />
    </SidePanel>
  )
}

export function ComposeBelow(props: Props) {
  const t = useT()
  const { writing, state, close } = props.compose
  const [whole, setWhole] = useState(false)
  if (!writing) return null
  const people = [writing.to, writing.cc, writing.bcc].flatMap(readAll).map(nameOf)
  const isFolded = !whole && !writing.renamed && people.length > 0
  return (
    <Stack gap={3}>
      <Row gap={2}>
        <Text>{isFolded ? `${t(`compose.${writing.title}`)} · ${t('to')} ${people.slice(0, NAMED).join(', ')}${people.length > NAMED ? ` +${people.length - NAMED}` : ''}` : t(`compose.${writing.title}`)}</Text>
        {isFolded ? <Button variant="text" onPress={() => setWhole(true)}>{t('change')}</Button> : null}
        <Text tone="muted" size="small">{state === 'clean' ? '' : t(`draft.${state}`)}</Text>
        <Spacer />
        <IconButton icon="close" label={t('close')} onPress={() => void close()} />
      </Row>
      {isFolded ? null : <Heads {...props} writing={writing} />}
      <Sheet {...props} writing={writing} />
    </Stack>
  )
}
