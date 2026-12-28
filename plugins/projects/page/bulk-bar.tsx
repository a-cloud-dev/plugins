import { Menu, useState } from '@a-cloud/ui'
import { BulkFields } from './bulk-fields.tsx'
import { ChosenBar, type Chosen } from './chosen-bar.tsx'
import { may, ROLE, useText } from './model.ts'
import type { Change } from './moving.ts'
import type { Config, Person, ProjectView } from './types.ts'

const NONE = 'none'
const MOST = 49

type BulkBarProps = Chosen & { project: ProjectView; projects: ProjectView[]; config: Config; people: Person[]; canPlace?: boolean }

export function BulkBar({ project, projects, config, people, canPlace = false, ...chosen }: BulkBarProps) {
  const t = useText()
  const [filling, setFilling] = useState(false)
  const run = (change: Change) => {
    setFilling(false)
    void chosen.changing.run([{ ids: chosen.ids, change }], chosen.issues)
  }
  const named = (entries: { id: number; name: string }[]) => entries.slice(0, MOST).map((entry) => ({ id: String(entry.id), label: entry.name }))
  const extra = [
    { id: 'fields', label: t('prj.bulk.fields'), icon: 'edit' } as const,
    ...(canPlace ? [{ id: 'top', label: t('prj.bulk.place.top'), icon: 'list' } as const, { id: 'bottom', label: t('prj.bulk.place.bottom'), icon: 'list' } as const] : []),
    ...(may(project, 'archive') ? [{ id: 'archive', label: t('prj.issue.archive'), icon: 'package' } as const] : []),
  ]
  const choose = (id: string) => {
    if (id === 'top' || id === 'bottom') run({ place: id })
    else if (id === 'archive') run({ patch: { archived: true } })
    else setFilling(true)
  }
  const targets = projects.filter((entry) => entry.id !== project.id && !entry.archived && entry.role >= ROLE.member)
  return (
    <>
      <ChosenBar {...chosen} extra={extra} onExtra={choose} targets={targets} mayRemove={may(project, 'remove')}>
        <Menu label={t('prj.field.status')} items={named(config.statuses)} onChoose={(id) => run({ statusId: Number(id) })} />
        <Menu label={t('prj.field.assignee')} items={[{ id: NONE, label: t('prj.unassigned') }, ...people.slice(0, MOST).map((person) => ({ id: person.id, label: person.name }))]} onChoose={(id) => run({ patch: { assigneeId: id === NONE ? null : id } })} />
        {project.kind === 'scrum' ? <Menu label={t('prj.field.sprint')} items={[{ id: NONE, label: t('prj.backlog.title') }, ...named(config.sprints)]} onChoose={(id) => run({ sprintId: id === NONE ? null : Number(id) })} /> : null}
      </ChosenBar>
      {filling ? <BulkFields project={project.key} config={config} people={people} scrum={project.kind === 'scrum'} onApply={run} onClose={() => setFilling(false)} /> : null}
    </>
  )
}
