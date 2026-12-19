import { useState } from 'react'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { ChoiceGroup } from '@/ui/kit'
import { projectsApi } from '../data/projectsApi'
import { useProjectsT } from '../messages'
import { act } from '../model/act'
import { goTo } from '../model/nav'

export function ProjectDialog({ onClose }: { onClose: () => void }) {
  const t = useProjectsT()
  const [draft, setDraft] = useState({ name: '', key: '', kind: 'scrum' })
  const { name, key, kind } = draft
  const derived = key || name.replace(/[^A-Za-z]/g, '').slice(0, 4).toUpperCase()
  const valid = name.trim() !== '' && /^[A-Z][A-Z0-9]{1,9}$/.test(derived)
  const submit = async () => {
    const created = await act(() => projectsApi.createProject({ key: derived, name: name.trim(), kind }))
    if (created) goTo(`/projects/${created.key}/${created.kind === 'scrum' ? 'backlog' : 'board'}`)
  }
  return (
    <Dialog open onOpenChange={(next) => (next ? undefined : onClose())} title={t('prj.project.create')} width={460}>
      <form
        onSubmit={(event) => {
          event.preventDefault()
          if (valid) void submit()
        }}
      >
        <div className="grid gap-4 pt-1">
          <TextField label={t('prj.project.name')} value={name} autoFocus onChange={(event) => setDraft({ ...draft, name: event.target.value })} />
          <TextField label={t('prj.project.key')} value={key || derived} helper={t('prj.project.keyHint')} onChange={(event) => setDraft({ ...draft, key: event.target.value.toUpperCase() })} />
          <ChoiceGroup
            label={t('prj.project.kind')}
            value={kind}
            onChange={(value) => setDraft({ ...draft, kind: value })}
            options={[
              { id: 'scrum', label: t('prj.kind.scrum') },
              { id: 'kanban', label: t('prj.kind.kanban') },
            ]}
          />
        </div>
        <DialogActions>
          <Button variant="quiet" onClick={onClose}>{t('prj.cancel')}</Button>
          <Button variant="filled" type="submit" disabled={!valid}>{t('prj.create')}</Button>
        </DialogActions>
      </form>
    </Dialog>
  )
}
