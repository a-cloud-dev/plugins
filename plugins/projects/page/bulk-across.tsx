import { Menu, useState } from '@a-cloud/ui'
import { ACROSS, BulkFields } from './bulk-fields.tsx'
import { ChosenBar, type Chosen } from './chosen-bar.tsx'
import { isWritable, may, PRIORITIES, useText } from './model.ts'
import type { Change } from './moving.ts'
import type { Frame, IssueRow, Names } from './types.ts'
import type { Step } from './undo.ts'

const NONE = 'none'
const MOST = 49

function statusSteps(issues: IssueRow[], names: Names, name: string): { steps: Step[]; without: number } {
  const steps = new Map<number, number[]>()
  let without = 0
  for (const issue of issues) {
    const status = names.statuses.find((entry) => entry.projectId === issue.projectId && entry.name === name)
    if (status) steps.set(status.id, [...(steps.get(status.id) ?? []), issue.id])
    else without += 1
  }
  return { steps: [...steps].map(([statusId, ids]) => ({ ids, change: { statusId } })), without }
}

export function BulkAcross({ frame, names, ...chosen }: Chosen & { frame: Frame; names: Names }) {
  const t = useText()
  const { ids, issues, changing } = chosen
  const taken = issues.filter((issue) => ids.includes(issue.id))
  const homes = new Set(taken.map((issue) => issue.projectId))
  const [filling, setFilling] = useState(false)
  const run = (change: Change) => {
    setFilling(false)
    void changing.run([{ ids, change }], issues)
  }
  const move = (name: string) => {
    const { steps, without } = statusSteps(taken, names, name)
    void changing.run(steps, issues, without)
  }
  const statuses = [...new Set(names.statuses.filter((status) => status.projectId !== undefined && homes.has(status.projectId)).map((status) => status.name))].slice(0, MOST)
  const people = new Map(issues.flatMap((issue) => (issue.assigneeId === null || issue.assigneeName === null || issue.assigneeId === frame.me ? [] : [[issue.assigneeId, issue.assigneeName] as const])))
  const persons = [{ id: frame.me, label: t('prj.bulk.me') }, { id: NONE, label: t('prj.unassigned') }, ...[...people].slice(0, MOST - 2).map(([id, label]) => ({ id, label }))]
  const knownPeople = [{ id: frame.me, name: t('prj.bulk.me') }, ...[...people].map(([id, name]) => ({ id, name }))]
  const mayRemove = frame.projects.filter((project) => homes.has(project.id)).every((project) => may(project, 'remove'))
  return (
    <>
      <ChosenBar {...chosen} extra={[{ id: 'fields', label: t('prj.bulk.fields'), icon: 'edit' }]} onExtra={() => setFilling(true)} targets={frame.projects.filter(isWritable)} mayRemove={mayRemove}>
        <Menu label={t('prj.field.status')} items={statuses.map((name) => ({ id: name, label: name }))} onChoose={move} />
        <Menu label={t('prj.field.assignee')} items={persons} onChoose={(id) => run({ patch: { assigneeId: id === NONE ? null : id } })} />
        <Menu label={t('prj.field.priority')} items={PRIORITIES.map((entry) => ({ id: String(entry.value), label: t(entry.key) }))} onChoose={(id) => run({ patch: { priority: Number(id) } })} />
      </ChosenBar>
      {filling ? <BulkFields config={ACROSS} people={knownPeople} scrum={false} onApply={run} onClose={() => setFilling(false)} /> : null}
    </>
  )
}
