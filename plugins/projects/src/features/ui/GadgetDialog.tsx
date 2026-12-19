import { useState } from 'react'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { Select } from '@/ui/kit'
import { projectsApi } from '../data/projectsApi'
import { useProjectsT } from '../messages'
import { act } from '../model/act'

const KINDS = ['list', 'count'] as const
const GROUPS = ['status', 'priority', 'assignee', 'type'] as const

export function GadgetDialog({ onClose }: { onClose: () => void }) {
  const t = useProjectsT()
  const [draft, setDraft] = useState({ title: '', kind: 'list', query: 'assignee = currentUser() AND statusCategory != Done', groupBy: 'status' })
  const { title, kind, query, groupBy } = draft
  const submit = async () => {
    const made = await act(() => projectsApi.addGadget({ title: title.trim(), kind, query, groupBy: kind === 'count' ? groupBy : undefined }))
    if (made) onClose()
  }
  return (
    <Dialog open onOpenChange={(next) => (next ? undefined : onClose())} title={t('prj.dashboard.add')} width={520}>
      <form onSubmit={(event) => { event.preventDefault(); if (title.trim()) void submit() }} className="grid gap-4 pt-1">
        <TextField label={t('prj.dashboard.title')} value={title} autoFocus onChange={(event) => setDraft({ ...draft, title: event.target.value })} />
        <div className="grid grid-cols-2 gap-4">
          <Select field width={240} label={t('prj.dashboard.kind')} value={kind} options={KINDS.map((id) => ({ value: id, label: t.by(`prj.dashboard.${id}`), text: t.by(`prj.dashboard.${id}`) }))} onChange={(value) => setDraft({ ...draft, kind: value })} />
          {kind === 'count' ? <Select field width={240} label={t('prj.dashboard.groupBy')} value={groupBy} options={GROUPS.map((id) => ({ value: id, label: t.by(`prj.group.${id}`), text: t.by(`prj.group.${id}`) }))} onChange={(value) => setDraft({ ...draft, groupBy: value })} /> : null}
        </div>
        <TextField label={t('prj.dashboard.query')} value={query} onChange={(event) => setDraft({ ...draft, query: event.target.value })} />
        <DialogActions>
          <Button variant="quiet" onClick={onClose}>{t('prj.cancel')}</Button>
          <Button variant="filled" type="submit" disabled={title.trim() === ''}>{t('prj.create')}</Button>
        </DialogActions>
      </form>
    </Dialog>
  )
}
