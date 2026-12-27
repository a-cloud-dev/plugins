import { Dialog, Form, Menu, Select, TextField, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useText } from './model.ts'
import type { Frame, Gadget } from './types.ts'

const KINDS = ['list', 'count', 'ring', 'matrix', 'trend', 'sprint', 'burndown', 'releases', 'activity', 'age', 'resolution', 'stays', 'note']
const START: Record<string, string> = { sprint: '', burndown: '', releases: '', activity: '', age: 'statusCategory != Done', resolution: '', stays: '', note: '' }
const GROUPS = ['status', 'priority', 'assignee', 'type', 'project', 'sprint']
const PARTED = [...GROUPS, 'labels', 'component', 'fixVersion']
const FIRST_QUERY = 'assignee = currentUser() AND statusCategory != Done'

export type GadgetDraft = Omit<Gadget, 'id'>

export type GadgetAction = 'up' | 'down' | 'remove'

type GadgetDialogProps = { gadget: Gadget | null; place: { first: boolean; last: boolean }; onAct: (action: GadgetAction) => void; filters: Frame['filters']; error: string; onSave: (gadget: GadgetDraft) => Promise<boolean>; onClose: () => void }

export function GadgetDialog({ gadget, place, onAct, filters, error, onSave, onClose }: GadgetDialogProps) {
  const t = useText()
  const [draft, setDraft] = useState({ title: gadget?.title ?? '', kind: gadget?.kind ?? 'list', query: gadget?.query ?? FIRST_QUERY, groupBy: gadget?.groupBy ?? 'status', across: gadget?.across ?? 'status' })
  const set = (changes: Partial<typeof draft>) => setDraft({ ...draft, ...changes })
  const isGrouped = draft.kind === 'count' || draft.kind === 'ring' || draft.kind === 'matrix'
  const submit = async () => {
    const { groupBy, across, ...rest } = draft
    if (await onSave({ ...rest, groupBy: isGrouped ? groupBy : null, across: draft.kind === 'matrix' ? across : null })) onClose()
  }
  const choose = (kind: string) => {
    const isUntouched = draft.query === (START[draft.kind] ?? FIRST_QUERY)
    set({ kind, ...(kind === 'matrix' ? { groupBy: 'assignee', across: 'status' } : {}), ...(isUntouched || kind === 'note' || draft.kind === 'note' ? { query: START[kind] ?? FIRST_QUERY } : {}) })
  }
  const pick = (id: string) => {
    const filter = filters.find((entry) => String(entry.id) === id)
    if (filter) set({ query: filter.query, title: draft.title || filter.name })
  }
  const named = (ids: string[]) => ids.map((id) => ({ value: id, label: t(`prj.group.${id}`) }))
  const items = [
    ...(place.first ? [] : [{ id: 'up', label: t('prj.dashboard.up') } as const]),
    ...(place.last ? [] : [{ id: 'down', label: t('prj.dashboard.down') } as const]),
    { id: 'remove', label: t('prj.dashboard.remove'), icon: 'trash', danger: true, separator: true } as const,
  ]
  return (
    <Dialog title={gadget?.title ?? t('prj.dashboard.add')} open onClose={onClose}>
      <Form error={error} onSubmit={() => void submit()}>
        <TextField label={t('prj.dashboard.title')} required maxLength={100} value={draft.title} onChange={(title) => set({ title })} />
        <Select label={t('prj.dashboard.kind')} value={draft.kind} options={KINDS.map((id) => ({ value: id, label: t(`prj.dashboard.${id}`) }))} onChange={choose} />
        {isGrouped ? <Select label={t('prj.dashboard.groupBy')} value={draft.groupBy} options={named(draft.kind === 'matrix' ? GROUPS : PARTED)} onChange={(groupBy) => set({ groupBy })} /> : null}
        {draft.kind === 'matrix' ? <Select label={t('prj.dashboard.across')} value={draft.across} options={named(GROUPS)} onChange={(across) => set({ across })} /> : null}
        {draft.kind !== 'note' && filters.length > 0 ? <Select label={t('prj.dashboard.filter')} value={String(filters.find((filter) => filter.query === draft.query)?.id ?? '')} options={[{ value: '', label: '—' }, ...filters.map((filter) => ({ value: String(filter.id), label: filter.name }))]} onChange={pick} /> : null}
        {draft.kind === 'note' ? <TextField label={t('prj.dashboard.text')} multiline maxLength={2000} value={draft.query} onChange={(query) => set({ query })} /> : <TextField label={t('prj.dashboard.query')} maxLength={2000} value={draft.query} onChange={(query) => set({ query })} />}
        <Buttons label={t(gadget ? 'prj.save' : 'prj.create')} disabled={draft.title.trim() === ''} onClose={onClose}>
          {gadget ? <Menu label={t('prj.more')} icon="more" items={items} onChoose={(id) => { onClose(); onAct(id as GadgetAction) }} /> : null}
        </Buttons>
      </Form>
    </Dialog>
  )
}
