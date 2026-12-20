import { useState } from 'react'
import type { MentionPerson } from '@/types/api'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { notify } from '@/ui/hooks/snackbar'
import { useLoadOnChange } from '@/ui/hooks/useLoadOnChange'
import { projectsApi } from '../data/projectsApi'
import { act, attempt } from '../model/act'
import { PRIORITIES } from '../model/meta'
import { useScope } from '../state/context'
import { TagIcon, Trash2Icon } from 'lucide-react'

type Body = { statusId?: number; sprintId?: number | null; addLabel?: string; patch?: { priority?: number; assigneeId?: number | null; versionIds?: number[] } }

export function BulkBar({ ids, onDone }: { ids: number[]; onDone: () => void }) {
  const { t, config, project } = useScope()
  const [people, setPeople] = useState<MentionPerson[]>([])
  const [labelling, setLabelling] = useState<string | null>(null)
  useLoadOnChange(String(project.id), () => void attempt(() => projectsApi.people(project.id, '')).then((found) => setPeople(found ?? [])))
  const run = async (body: Body, remove = false) => {
    const result = await act(() => projectsApi.bulk({ ids, ...body, delete: remove }), 'result')
    if (result) {
      notify(t('prj.bulk.done', { changed: result.changed, failed: result.failed }))
      onDone()
    }
  }
  const status: MenuEntry[] = config.statuses.map((entry) => ({ id: `s${entry.id}`, label: entry.name, onSelect: () => void run({ statusId: entry.id }) }))
  const priority: MenuEntry[] = PRIORITIES.map((entry) => ({ id: `p${entry.value}`, label: t(entry.key), onSelect: () => void run({ patch: { priority: entry.value } }) }))
  const assignee: MenuEntry[] = [{ id: 'none', label: t('prj.unassigned'), onSelect: () => void run({ patch: { assigneeId: null } }) }, ...people.map((person) => ({ id: `u${person.id}`, label: person.displayName, onSelect: () => void run({ patch: { assigneeId: person.id } }) }))]
  const sprint: MenuEntry[] = [{ id: 'backlog', label: t('prj.backlog.title'), onSelect: () => void run({ sprintId: null }) }, ...config.sprints.map((entry) => ({ id: `r${entry.id}`, label: entry.name, onSelect: () => void run({ sprintId: entry.id }) }))]
  const version: MenuEntry[] = config.versions.filter((entry) => !entry.archived).map((entry) => ({ id: `v${entry.id}`, label: entry.name, onSelect: () => void run({ patch: { versionIds: [entry.id] } }) }))
  const menu = (label: string, entries: MenuEntry[]) => (entries.length > 0 ? <Menu trigger={<Button variant="outlined" compact>{label}</Button>} entries={entries} /> : null)
  return (
    <div className="flex w-full flex-wrap items-center gap-2 sm:w-auto">
      <span className="text-sm font-medium">{t('prj.bulk.selected', { n: ids.length })}</span>
      {menu(t('prj.field.status'), status)}
      {menu(t('prj.field.priority'), priority)}
      {menu(t('prj.field.assignee'), assignee)}
      {menu(t('prj.field.sprint'), sprint)}
      {menu(t('prj.field.versions'), version)}
      <Button variant="outlined" compact icon={TagIcon} onClick={() => setLabelling('')}>{t('prj.bulk.addLabel')}</Button>
      <Button variant="quiet" compact icon={Trash2Icon} onClick={() => void run({}, true)}>{t('prj.delete')}</Button>
      {labelling !== null ? (
        <Dialog open onOpenChange={(next) => (next ? undefined : setLabelling(null))} title={t('prj.bulk.addLabel')} width={400}>
          <form onSubmit={(event) => { event.preventDefault(); const label = labelling.trim(); if (label && !/\s/.test(label)) void run({ addLabel: label }).then(() => setLabelling(null)) }}>
            <TextField label={t('prj.bulk.label')} value={labelling} autoFocus onChange={(event) => setLabelling(event.target.value)} />
            <DialogActions>
              <Button variant="quiet" onClick={() => setLabelling(null)}>{t('prj.cancel')}</Button>
              <Button variant="filled" type="submit" disabled={labelling.trim() === '' || /\s/.test(labelling.trim())}>{t('prj.add')}</Button>
            </DialogActions>
          </form>
        </Dialog>
      ) : null}
    </div>
  )
}
