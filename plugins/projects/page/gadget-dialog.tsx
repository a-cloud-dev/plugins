import { Button, Dialog, Form, Row, Select, TextField, useState } from '@a-cloud/ui'
import { useText } from './model.ts'
import type { Frame, Gadget } from './types.ts'

const KINDS = ['list', 'count', 'matrix', 'trend']
const GROUPS = ['status', 'priority', 'assignee', 'type', 'project']
const FIRST_QUERY = 'assignee = currentUser() AND statusCategory != Done'

export type GadgetDraft = Omit<Gadget, 'id'>

type GadgetDialogProps = { gadget: Gadget | null; filters: Frame['filters']; error: string; onSave: (gadget: GadgetDraft) => Promise<boolean>; onClose: () => void }

export function GadgetDialog({ gadget, filters, error, onSave, onClose }: GadgetDialogProps) {
  const t = useText()
  const [draft, setDraft] = useState({ title: gadget?.title ?? '', kind: gadget?.kind ?? 'list', query: gadget?.query ?? FIRST_QUERY, groupBy: gadget?.groupBy ?? 'status', across: gadget?.across ?? 'status' })
  const set = (changes: Partial<typeof draft>) => setDraft({ ...draft, ...changes })
  const isGrouped = draft.kind === 'count' || draft.kind === 'matrix'
  const submit = async () => {
    const { groupBy, across, ...rest } = draft
    if (await onSave({ ...rest, groupBy: isGrouped ? groupBy : null, across: draft.kind === 'matrix' ? across : null })) onClose()
  }
  const pick = (id: string) => {
    const filter = filters.find((entry) => String(entry.id) === id)
    if (filter) set({ query: filter.query, title: draft.title || filter.name })
  }
  const groups = GROUPS.map((id) => ({ value: id, label: t(`prj.group.${id}`) }))
  return (
    <Dialog title={gadget?.title ?? t('prj.dashboard.add')} open onClose={onClose}>
      <Form error={error} onSubmit={() => void submit()}>
        <TextField label={t('prj.dashboard.title')} required autoFocus maxLength={100} value={draft.title} onChange={(title) => set({ title })} />
        <Select label={t('prj.dashboard.kind')} value={draft.kind} options={KINDS.map((id) => ({ value: id, label: t(`prj.dashboard.${id}`) }))} onChange={(kind) => set(kind === 'matrix' ? { kind, groupBy: 'assignee', across: 'status' } : { kind })} />
        {isGrouped ? <Select label={t('prj.dashboard.groupBy')} value={draft.groupBy} options={groups} onChange={(groupBy) => set({ groupBy })} /> : null}
        {draft.kind === 'matrix' ? <Select label={t('prj.dashboard.across')} value={draft.across} options={groups} onChange={(across) => set({ across })} /> : null}
        {filters.length > 0 ? <Select label={t('prj.dashboard.filter')} value={String(filters.find((filter) => filter.query === draft.query)?.id ?? '')} options={[{ value: '', label: '—' }, ...filters.map((filter) => ({ value: String(filter.id), label: filter.name }))]} onChange={pick} /> : null}
        <TextField label={t('prj.dashboard.query')} maxLength={2000} value={draft.query} onChange={(query) => set({ query })} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
          <Button type="submit" variant="filled" disabled={draft.title.trim() === ''}>{t(gadget ? 'prj.save' : 'prj.create')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
