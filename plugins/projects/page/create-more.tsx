import { Button, DateField, FileField, Row, Select, TextField, useState } from '@a-cloud/ui'
import { Labels } from './issue-labels.tsx'
import { useText } from './model.ts'
import type { Needed } from './needed-fields.tsx'
import type { Epic } from './picks.ts'
import type { Config } from './types.ts'

export type More = { sprint: string | null; epic: string; labels: string[]; dueDate: string; points: string; files: string[] }

export const NO_MORE: More = { sprint: null, epic: '', labels: [], dueDate: '', points: '', files: [] }

type CreateMoreProps = { more: More; sprints: Config['sprints'] | null; sprint: string; epics: Epic[] | null; labels: string[] | null; needs: string[]; onChange: (more: More) => void; children: ReturnType<typeof Needed> }

export function CreateMore({ more, sprints, sprint, epics, labels, needs, onChange, children }: CreateMoreProps) {
  const t = useText()
  const [open, setOpen] = useState(false)
  const set = (changes: Partial<More>) => onChange({ ...more, ...changes })
  if (!open) return <Row gap={2}><Button variant="text" onPress={() => setOpen(true)}>{t('prj.issue.more')}</Button></Row>
  return (
    <>
      {sprints ? <Select label={t('prj.field.sprint')} value={sprint} options={[{ value: '', label: t('prj.backlog.title') }, ...sprints.map((entry) => ({ value: String(entry.id), label: entry.name }))]} onChange={(next) => set({ sprint: next })} /> : null}
      {epics && epics.length > 0 ? <Select label={t('prj.field.epic')} search value={more.epic} options={[{ value: '', label: t('prj.group.noEpic') }, ...epics.map((epic) => ({ value: String(epic.id), label: `${epic.key} ${epic.summary}`.slice(0, 500) }))]} onChange={(epic) => set({ epic })} /> : null}
      {labels ? <Labels plain value={more.labels} known={labels} disabled={false} onChange={(next) => set({ labels: next })} /> : null}
      {needs.includes('dueDate') ? null : <DateField label={t('prj.field.dueDate')} value={more.dueDate} onChange={(dueDate) => set({ dueDate })} />}
      {needs.includes('points') ? null : <TextField label={t('prj.field.points')} maxLength={8} value={more.points} onChange={(points) => set({ points })} />}
      {children}
      <FileField label={t('prj.attachments')} multiple onChange={(picked) => set({ files: picked.map((file) => file.id) })} />
    </>
  )
}
