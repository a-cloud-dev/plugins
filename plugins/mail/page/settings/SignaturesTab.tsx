import { Button, Checkbox, Dialog, Form, List, ListItem, RichText, Row, Section, TextField, useState, useT } from '@a-cloud/ui'
import { post, put, remove } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import type { SignatureRow } from '../shared/types.ts'
import { plain } from '../state/writing.ts'
import type { TabProps } from './tab.ts'

function SignatureDialog({ signature, first, teller, here, onClose }: { signature?: SignatureRow; first: boolean; teller: Teller; here: string; onClose: () => void }) {
  const t = useT()
  const [name, setName] = useState(signature?.name ?? (first ? t('signature') : ''))
  const [body, setBody] = useState(signature?.body ?? null)
  const [forNew, setForNew] = useState(signature?.for_new ?? first)
  const [forReplies, setForReplies] = useState(signature?.for_replies ?? first)
  const save = async () => {
    const input = { name, body, for_new: forNew, for_replies: forReplies }
    const done = signature ? await teller.run('put', put(`/signatures/${signature.id}`), input, here) : await teller.run('post', post('/signatures'), input, here)
    if (done) onClose()
  }
  return (
    <Dialog title={signature ? t('signature.edit') : t('signature.new')} open onClose={onClose}>
      <Form onSubmit={() => void save()}>
        <TextField label={t('name')} value={name} maxLength={80} autoFocus onChange={setName} />
        <RichText label={t('signature')} value={signature?.body ?? null} placeholder={t('signature.write')} onChange={setBody} onSave={setBody} />
        <Checkbox label={t('signature.fresh')} checked={forNew} onChange={setForNew} />
        <Checkbox label={t('signature.replies')} checked={forReplies} onChange={setForReplies} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" type="submit" disabled={name.trim() === '' || teller.busy}>{t('save')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}

export function SignaturesTab({ view, teller, here }: TabProps) {
  const t = useT()
  const [asked, setAsked] = useState<{ signature?: SignatureRow; removing?: boolean } | null>(null)
  const rows = view.frame.signatures
  const uses = (row: SignatureRow) => [row.for_new ? t('signature.fresh') : '', row.for_replies ? t('signature.replies') : ''].filter(Boolean).join(' · ')
  return (
    <Section title={t('tab.signatures')} hint={t('signature.why')}>
      <List empty={t('signature.empty')}>
        {rows.map((row) => (
          <ListItem key={row.id} title={row.name} description={[plain(row.body).replaceAll('\n', ' '), uses(row)].filter(Boolean).join(' – ')} leading={[{ kind: 'icon', icon: 'edit', label: t('signature') }]} actions={[{ id: 'edit', icon: 'edit', label: t('edit') }, { id: 'remove', icon: 'trash', label: t('remove') }]} onAction={(id) => setAsked({ signature: row, removing: id === 'remove' })} />
        ))}
      </List>
      <Button variant="outlined" onPress={() => setAsked({})}>{t('signature.new')}</Button>
      {asked && !asked.removing ? <SignatureDialog signature={asked.signature} first={rows.length === 0} teller={teller} here={here} onClose={() => setAsked(null)} /> : null}
      {asked?.signature && asked.removing ? <Confirm title={t('signature.remove')} why={asked.signature.name} onClose={() => setAsked(null)} onYes={() => void teller.run('delete', remove(`/signatures/${asked.signature?.id}`), {}, here)} /> : null}
    </Section>
  )
}
