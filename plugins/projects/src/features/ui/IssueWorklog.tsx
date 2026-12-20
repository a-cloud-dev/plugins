import { useState } from 'react'
import type { IssueDetailView } from '@/types/api'
import { Button, IconButton } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { DateField } from '@/ui/kit'
import { useLocale } from '@/i18n'
import { projectsApi } from '../data/projectsApi'
import { act } from '../model/act'
import { minutesText, parseMinutes } from '../model/format'
import { useScope } from '../state/context'
import { ClockIcon, Trash2Icon } from 'lucide-react'

function LogDialog({ issueId, onClose }: { issueId: number; onClose: () => void }) {
  const { t } = useScope()
  const locale = useLocale()
  const [draft, setDraft] = useState<{ time: string; day: string | null; note: string }>({ time: '', day: null, note: '' })
  const minutes = parseMinutes(draft.time)
  const submit = async () => {
    if (typeof minutes !== 'number') return
    if (await act(() => projectsApi.addWorklog(issueId, { minutes, workedOn: draft.day ?? undefined, note: draft.note }))) onClose()
  }
  return (
    <Dialog open onOpenChange={(next) => (next ? undefined : onClose())} title={t('prj.worklog.add')} width={440}>
      <form onSubmit={(event) => { event.preventDefault(); void submit() }} className="grid gap-4 pt-1">
        <TextField label={t('prj.worklog.time')} value={draft.time} autoFocus onChange={(event) => setDraft({ ...draft, time: event.target.value })} />
        <DateField locale={locale} label={t('prj.worklog.date')} value={draft.day} onChange={(day) => setDraft({ ...draft, day })} openLabel={t('prj.pickDate')} />
        <TextField label={t('prj.worklog.note')} value={draft.note} onChange={(event) => setDraft({ ...draft, note: event.target.value })} />
        <DialogActions>
          <Button variant="quiet" onClick={onClose}>{t('prj.cancel')}</Button>
          <Button variant="filled" type="submit" disabled={typeof minutes !== 'number' || minutes <= 0}>{t('prj.add')}</Button>
        </DialogActions>
      </form>
    </Dialog>
  )
}

export function IssueWorklog({ detail }: { detail: IssueDetailView }) {
  const { t, canEdit } = useScope()
  const [logging, setLogging] = useState(false)
  const editable = canEdit && detail.mayEdit
  if (detail.worklogs.length === 0 && !editable) return null
  return (
    <section className="grid grid-cols-1 gap-1">
      <div className="flex min-h-control items-center gap-2">
        <h3 className="text-xs font-medium text-subtle">{t('prj.worklog.title')}</h3>
        {detail.timeSpent > 0 ? <span className="text-xs text-muted-foreground">{t('prj.worklog.logged', { time: minutesText(detail.timeSpent) })}</span> : null}
        <span className="flex-1" />
        {editable ? <Button variant="quiet" compact icon={ClockIcon} onClick={() => setLogging(true)}>{t('prj.worklog.add')}</Button> : null}
      </div>
      {detail.worklogs.length === 0 ? <p className="text-sm text-muted-foreground">{t('prj.worklog.none')}</p> : (
        <ul className="m-0 list-none divide-y divide-border p-0">
          {detail.worklogs.map((entry) => (
            <li key={entry.id} className="flex min-h-row items-center gap-2 text-sm">
              <span className="w-16 shrink-0 font-medium tabular-nums">{minutesText(entry.minutes)}</span>
              <span className="min-w-0 flex-1 truncate text-muted-foreground">{[entry.userName, entry.workedOn, entry.note].filter(Boolean).join(' · ')}</span>
              {editable ? <IconButton small icon={Trash2Icon} label={t('prj.worklog.delete')} onClick={() => void act(() => projectsApi.deleteWorklog(entry.id))} /> : null}
            </li>
          ))}
        </ul>
      )}
      {logging ? <LogDialog issueId={detail.issue.id} onClose={() => setLogging(false)} /> : null}
    </section>
  )
}
