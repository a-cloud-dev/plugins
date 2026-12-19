import { useState } from 'react'
import type { ReleaseView } from '@/types/api'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { DateField } from '@/ui/kit'
import { useLocale } from '@/i18n'
import { projectsApi } from '../data/projectsApi'
import { useProjectsT } from '../messages'
import { act } from '../model/act'
import { useScope } from '../state/context'

export function ReleaseDialog({ release, onClose }: { release: ReleaseView | null; onClose: () => void }) {
  const t = useProjectsT()
  const locale = useLocale()
  const { project } = useScope()
  const [draft, setDraft] = useState<{ name?: string; start?: string | null; due?: string | null; description?: string }>({})
  const name = draft.name ?? release?.name ?? ''
  const start = draft.start === undefined ? (release?.startDate ?? null) : draft.start
  const due = draft.due === undefined ? (release?.releaseDate ?? null) : draft.due
  const description = draft.description ?? release?.description ?? ''
  const submit = async () => {
    const change = release
      ? ({ action: 'updateVersion', id: release.id, name: name.trim(), startDate: start ?? undefined, releaseDate: due ?? undefined, description } as const)
      : ({ action: 'addVersion', name: name.trim(), releaseDate: due ?? undefined } as const)
    const saved = await act(() => projectsApi.configure(project.id, change))
    if (saved) onClose()
  }
  return (
    <Dialog open onOpenChange={(next) => (next ? undefined : onClose())} title={release ? t('prj.release.edit') : t('prj.release.new')} width={480}>
      <form onSubmit={(event) => { event.preventDefault(); if (name.trim()) void submit() }} className="grid gap-4 pt-1">
        <TextField label={t('prj.release.name')} value={name} autoFocus onChange={(event) => setDraft({ ...draft, name: event.target.value })} />
        <div className="grid grid-cols-2 gap-4">
          {release ? <DateField locale={locale} label={t('prj.release.start')} value={start} onChange={(value) => setDraft({ ...draft, start: value })} openLabel={t('prj.pickDate')} /> : null}
          <DateField locale={locale} label={t('prj.release.date')} value={due} onChange={(value) => setDraft({ ...draft, due: value })} openLabel={t('prj.pickDate')} min={start ?? undefined} />
        </div>
        {release ? <TextField label={t('prj.release.description')} value={description} onChange={(event) => setDraft({ ...draft, description: event.target.value })} /> : null}
        <DialogActions>
          <Button variant="quiet" onClick={onClose}>{t('prj.cancel')}</Button>
          <Button variant="filled" type="submit" disabled={name.trim() === ''}>{release ? t('prj.save') : t('prj.create')}</Button>
        </DialogActions>
      </form>
    </Dialog>
  )
}
