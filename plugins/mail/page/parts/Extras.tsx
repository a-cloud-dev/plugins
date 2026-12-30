import { Dialog, List, ListItem, Menu, useState, useT } from '@a-cloud/ui'
import { get, post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { isAddress } from '../shared/people.ts'
import type { Texts } from '../shared/format.ts'
import type { Frame, TemplateRow } from '../shared/types.ts'
import type { Compose } from '../state/useCompose.ts'
import { hasSubject, linked, signed, templated, type Writing } from '../state/writing.ts'
import { FromFiles } from './FromFiles.tsx'
import { TemplateDialog } from './TemplateDialog.tsx'

type Props = { frame: Frame; compose: Compose; teller: Teller; writing: Writing }
type MenuItems = Parameters<typeof Menu>[0]['items']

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

export function Extras({ frame, compose, teller, writing }: Props) {
  const t = useT()
  const [picking, setPicking] = useState(false)
  const [templates, setTemplates] = useState<TemplateRow[] | null>(null)
  const [saving, setSaving] = useState(false)
  const signature = frame.signatures.find((one) => one.id === writing.signature)
  const listTemplates = async () => setTemplates(templates ? null : await teller.ask<never>('get', get('/templates')))
  const items = extrasOf(t, frame, writing)
  const choose = (id: string) => {
    if (id === 'subject') return compose.show({ renamed: true })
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
      <FromFiles
        open={picking}
        people={[...writing.to, ...writing.cc, ...writing.bcc].map((one) => one.address).filter(isAddress)}
        teller={teller}
        onCopy={compose.attachDrive}
        onLink={(file) => {
          compose.set({ body: linked(writing.body, file, signature) })
          teller.say(t('attach.linked'))
        }}
        onClose={() => setPicking(false)}
      />
    </>
  )
}
