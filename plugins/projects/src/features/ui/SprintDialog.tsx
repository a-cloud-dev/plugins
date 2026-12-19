import { useState } from 'react'
import type { SprintView } from '@/types/api'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { DateField, Select } from '@/ui/kit'
import { useLocale } from '@/i18n'
import { projectsApi } from '../data/projectsApi'
import { useProjectsT } from '../messages'
import { act } from '../model/act'

const DAY = 86_400

function seconds(iso: string): number {
  return Math.floor(new Date(`${iso}T09:00:00`).getTime() / 1000)
}

function isoIn(days: number): string {
  return new Date(Date.now() + days * DAY * 1000).toISOString().slice(0, 10)
}

type Draft = { name?: string; goal?: string; start?: string | null; end?: string | null; target?: string }

type Props = { kind: 'start' | 'complete'; sprint: SprintView; others: SprintView[]; counts?: { done: number; open: number }; onClose: () => void }

export function SprintDialog({ kind, sprint, others, counts, onClose }: Props) {
  const t = useProjectsT()
  const locale = useLocale()
  const [draft, setDraft] = useState<Draft>({})
  const name = draft.name ?? sprint.name
  const goal = draft.goal ?? sprint.goal
  const start = draft.start === undefined ? isoIn(0) : draft.start
  const end = draft.end === undefined ? isoIn(14) : draft.end
  const target = draft.target ?? 'backlog'
  const patch = (next: Draft) => setDraft({ ...draft, ...next })
  const submit = async () => {
    const done =
      kind === 'start'
        ? start && end && (await act(() => projectsApi.startSprint(sprint.id, { name, goal, startsAt: seconds(start), endsAt: seconds(end) })))
        : await act(() => projectsApi.completeSprint(sprint.id, { moveTo: target === 'backlog' ? undefined : Number(target) }))
    if (done) onClose()
  }
  const valid = kind === 'complete' || (start !== null && end !== null && end >= start && name.trim() !== '')
  return (
    <Dialog open onOpenChange={(next) => (next ? undefined : onClose())} title={kind === 'start' ? t('prj.sprint.startTitle', { name: sprint.name }) : t('prj.sprint.completeTitle', { name: sprint.name })} width={460}>
      <div className="grid gap-4 pt-1">
        {kind === 'start' ? (
          <>
            <TextField label={t('prj.sprint.name')} value={name} onChange={(event) => patch({ name: event.target.value })} />
            <TextField label={t('prj.sprint.goal')} value={goal} onChange={(event) => patch({ goal: event.target.value })} />
            <div className="grid grid-cols-2 gap-4">
              <DateField locale={locale} label={t('prj.sprint.starts')} value={start} onChange={(value) => patch({ start: value })} openLabel={t('prj.pickDate')} />
              <DateField locale={locale} label={t('prj.sprint.ends')} value={end} onChange={(value) => patch({ end: value })} openLabel={t('prj.pickDate')} min={start ?? undefined} />
            </div>
          </>
        ) : (
          <>
            {counts ? <p className="text-sm text-muted-foreground">{t('prj.sprint.completeSummary', counts)}</p> : null}
          <Select field label={t('prj.sprint.moveOpen')} value={target} options={[{ value: 'backlog', label: t('prj.backlog.title'), text: t('prj.backlog.title') }, ...others.map((other) => ({ value: String(other.id), label: other.name, text: other.name }))]} onChange={(value) => patch({ target: value })} />
          </>
        )}
      </div>
      <DialogActions>
        <Button variant="quiet" onClick={onClose}>{t('prj.cancel')}</Button>
        <Button variant="filled" disabled={!valid} onClick={() => void submit()}>{kind === 'start' ? t('prj.sprint.start') : t('prj.sprint.complete')}</Button>
      </DialogActions>
    </Dialog>
  )
}
