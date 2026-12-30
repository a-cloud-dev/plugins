import { Dialog, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import { post, type Shelf } from '../generated.ts'
import { OneOf } from './Fields.tsx'
import { useKinds } from './said.ts'
import type { Browsing } from './useShelf.ts'

export type Draft = { sender: string; words: string; kind: string; tag: string }

export const BLANK: Draft = { sender: '', words: '', kind: '', tag: '' }

export function Rule({ start, shelf, browsing, onClose }: { start: Draft; shelf: Shelf; browsing: Browsing; onClose: () => void }) {
  const t = useT()
  const { offered } = useKinds()
  const [draft, setDraft] = useState(start)
  const { sender, words, kind, tag } = draft
  const put = (more: Partial<Draft>) => setDraft({ ...draft, ...more })
  const isReady = (sender !== '' || words.trim() !== '') && (kind !== '' || tag !== '')
  const save = async () => {
    if (await browsing.act.run('post', post('/rules'), draft, { done: 'rule.kept' })) onClose()
  }
  return (
    <Dialog title={t('rule.add')} open onClose={onClose} confirm={{ label: t('save'), disabled: !isReady }} onConfirm={() => void save()}>
      <Stack gap={3}>
        <Text tone="muted">{t('rule.when')}</Text>
        <OneOf label={t('rule.sender')} value={null} proposed={sender} options={shelf.senders} onName={(name) => put({ sender: name })} />
        <TextField label={t('rule.words')} value={words} onChange={(next) => put({ words: next })} />
        <Text tone="muted">{t('rule.then')}</Text>
        <OneOf label={t('rule.tag')} value={null} proposed={tag} options={shelf.tags} onName={(name) => put({ tag: name })} />
        <OneOf label={t('rule.kind')} value={null} proposed={kind} options={offered(shelf.kinds)} onName={(name) => put({ kind: name })} />
      </Stack>
    </Dialog>
  )
}
