import { Button, Menu, Row, Text, useState } from '@a-cloud/ui'
import { AskName } from './ask.tsx'
import { Confirm } from './bulk-bar.tsx'
import { type Asked, Relocate } from './bulk-more.tsx'
import { isWritable, may, PRIORITIES, useText } from './model.ts'
import { outcome, useBulk, type Change, type Total } from './moving.ts'
import type { Frame, IssueRow, Names } from './types.ts'

const NONE = 'none'
const MOST = 49

export type Step = { ids: number[]; change: Change }

export function statusSteps(issues: IssueRow[], names: Names, name: string): { steps: Step[]; without: number } {
  const steps = new Map<number, number[]>()
  let without = 0
  for (const issue of issues) {
    const status = names.statuses.find((entry) => entry.projectId === issue.projectId && entry.name === name)
    if (status) steps.set(status.id, [...(steps.get(status.id) ?? []), issue.id])
    else without += 1
  }
  return { steps: [...steps].map(([statusId, ids]) => ({ ids, change: { statusId } })), without }
}

type Plan = Asked & { steps: Step[]; without: number }

type AcrossProps = { ids: number[]; frame: Frame; names: Names; issues: IssueRow[]; onDone: (said: string) => void; onNone: () => void }

export function BulkAcross({ ids, frame, names, issues, onDone, onNone }: AcrossProps) {
  const t = useText()
  const bulk = useBulk()
  const [done, setDone] = useState<number | null>(null)
  const [plan, setPlan] = useState<Plan | null>(null)
  const [opened, setOpened] = useState<'addLabel' | 'removeLabel' | 'relocate' | null>(null)
  const chosen = issues.filter((issue) => ids.includes(issue.id))
  const homes = new Set(chosen.map((issue) => issue.projectId))
  const run = async (steps: Step[], without = 0) => {
    setPlan(null)
    setOpened(null)
    setDone(0)
    const total: Total = { changed: 0, failed: without }
    for (const { ids: some, change } of steps) {
      const result = await bulk(some, change, (count) => setDone(total.changed + total.failed + count))
      if (typeof result === 'string') return onDone(result)
      total.changed += result.changed
      total.failed += result.failed
      total.reason ??= result.reason
    }
    onDone(outcome(t, total))
  }
  const all = (change: Change): Step[] => [{ ids, change }]
  const ask = (field: string, label: string, change: Change) => setPlan({ change, what: `${t(field)} → ${label}`, steps: all(change), without: 0 })
  const statuses = [...new Set(names.statuses.filter((status) => status.projectId !== undefined && homes.has(status.projectId)).map((status) => status.name))].slice(0, MOST)
  const priorities = PRIORITIES.map((entry) => ({ id: String(entry.value), label: t(entry.key) }))
  const people = new Map(issues.flatMap((issue) => (issue.assigneeId === null || issue.assigneeName === null || issue.assigneeId === frame.me ? [] : [[issue.assigneeId, issue.assigneeName] as const])))
  const persons = [{ id: frame.me, label: t('prj.bulk.me') }, { id: NONE, label: t('prj.unassigned') }, ...[...people].slice(0, MOST - 2).map(([id, label]) => ({ id, label }))]
  const labelOf = (entries: { id: string; label: string }[], id: string) => entries.find((entry) => entry.id === id)?.label ?? ''
  const targets = frame.projects.filter(isWritable)
  const mayRemove = frame.projects.filter((project) => homes.has(project.id)).every((project) => may(project, 'remove'))
  const more = (id: string) => {
    if (id === 'watch' || id === 'unwatch') void run(all({ watch: id === 'watch' }))
    else setOpened(id as typeof opened)
  }
  if (done !== null) return <Text>{t('prj.bulk.running', { done, total: ids.length })}</Text>
  return (
    <Row gap={2} wrap>
      <Text>{t('prj.bulk.selected', { n: ids.length })}</Text>
      <Menu label={t('prj.field.status')} items={statuses.map((name) => ({ id: name, label: name }))} onChoose={(name) => setPlan({ change: {}, what: `${t('prj.field.status')} → ${name}`, ...statusSteps(chosen, names, name) })} />
      <Menu label={t('prj.field.priority')} items={priorities} onChoose={(id) => ask('prj.field.priority', labelOf(priorities, id), { patch: { priority: Number(id) } })} />
      <Menu label={t('prj.field.assignee')} items={persons} onChoose={(id) => ask('prj.field.assignee', labelOf(persons, id), { patch: { assigneeId: id === NONE ? null : id } })} />
      <Menu
        label={t('prj.more')}
        icon="more"
        items={[
          { id: 'addLabel', label: t('prj.bulk.addLabel'), icon: 'tag' },
          { id: 'removeLabel', label: t('prj.bulk.removeLabel'), icon: 'close' },
          { id: 'watch', label: t('prj.bulk.watch'), icon: 'eye' },
          { id: 'unwatch', label: t('prj.bulk.unwatch'), icon: 'eye' },
          { id: 'relocate', label: t('prj.bulk.relocate'), icon: 'open' },
        ]}
        onChoose={more}
      />
      {mayRemove ? <Button variant="danger" onPress={() => setPlan({ change: { delete: true }, what: t('prj.bulk.deleteWarning'), steps: all({ delete: true }), without: 0 })}>{t('prj.delete')}</Button> : null}
      <Button variant="text" onPress={onNone}>{t('prj.list.selectNone')}</Button>
      {plan ? <Confirm asked={plan} count={ids.length} onYes={() => void run(plan.steps, plan.without)} onClose={() => setPlan(null)} /> : null}
      {opened === 'relocate' ? <Relocate projects={targets} onChoose={(project) => void run(all({ project }))} onClose={() => setOpened(null)} /> : null}
      {opened === 'addLabel' || opened === 'removeLabel' ? <AskName title={t(`prj.bulk.${opened}`)} label={t('prj.bulk.label')} save={t('prj.bulk.apply')} most={50} onSave={(typed) => { const name = typed.replace(/\s+/g, '-'); void run(all(opened === 'addLabel' ? { addLabel: name } : { removeLabel: name })) }} onClose={() => setOpened(null)} /> : null}
    </Row>
  )
}
