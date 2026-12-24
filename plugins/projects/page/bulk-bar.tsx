import { Button, Dialog, Menu, Row, Text, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { BulkMore, type Asked } from './bulk-more.tsx'
import { may, PRIORITIES, usePlural, useText } from './model.ts'
import { outcome, useBulk, type Change } from './moving.ts'
import type { Config, Person, ProjectView } from './types.ts'

type BulkBarProps = { ids: number[]; project: ProjectView; projects: ProjectView[]; config: Config; people: Person[]; canPlace?: boolean; onDone: (said: string) => void; onNone: () => void }

const NONE = 'none'

export function Confirm({ asked, count, onYes, onClose }: { asked: Asked; count: number; onYes: () => void; onClose: () => void }) {
  const t = useText()
  const plural = usePlural()
  return (
    <Dialog title={t('prj.bulk.confirm')} description={plural('prj.bulk.preview', count)} open onClose={onClose}>
      <Text>{asked.what}</Text>
      <Buttons label={t(asked.change.delete ? 'prj.delete' : 'prj.bulk.apply')} danger={asked.change.delete === true} onYes={onYes} onClose={onClose} />
    </Dialog>
  )
}

export function BulkBar({ ids, project, projects, config, people, canPlace = false, onDone, onNone }: BulkBarProps) {
  const t = useText()
  const bulk = useBulk()
  const [done, setDone] = useState<number | null>(null)
  const [asked, setAsked] = useState<Asked | null>(null)
  const run = async (change: Change) => {
    setAsked(null)
    setDone(0)
    const result = await bulk(ids, change, setDone)
    onDone(typeof result === 'string' ? result : outcome(t, result))
  }
  const menu = (field: string, entries: { id: string; label: string }[], change: (id: string) => Change) =>
    entries.length === 0 ? null : (
      <Menu label={t(field)} items={entries} onChoose={(id) => (field === 'prj.field.sprint' ? void run(change(id)) : setAsked({ change: change(id), what: `${t(field)} → ${entries.find((entry) => entry.id === id)?.label ?? ''}` }))} />
    )
  const named = (entries: { id: number; name: string }[]) => entries.slice(0, 49).map((entry) => ({ id: String(entry.id), label: entry.name }))
  const persons = people.slice(0, 49).map((person) => ({ id: person.id, label: person.name }))
  if (done !== null) return <Text>{t('prj.bulk.running', { done, total: ids.length })}</Text>
  return (
    <Row gap={2} wrap>
      <Text>{t('prj.bulk.selected', { n: ids.length })}</Text>
      {menu('prj.field.status', named(config.statuses), (id) => ({ statusId: Number(id) }))}
      {menu('prj.field.priority', PRIORITIES.map((entry) => ({ id: String(entry.value), label: t(entry.key) })), (id) => ({ patch: { priority: Number(id) } }))}
      {menu('prj.field.assignee', [{ id: NONE, label: t('prj.unassigned') }, ...persons], (id) => ({ patch: { assigneeId: id === NONE ? null : id } }))}
      {project.kind === 'scrum' ? menu('prj.field.sprint', [{ id: NONE, label: t('prj.backlog.title') }, ...named(config.sprints)], (id) => ({ sprintId: id === NONE ? null : Number(id) })) : null}
      {menu('prj.field.type', named(config.types.filter((type) => type.level === 1)), (id) => ({ patch: { typeId: Number(id) } }))}
      {menu('prj.field.components', named(config.components), (id) => ({ patch: { componentIds: [Number(id)] } }))}
      {menu('prj.field.versions', named(config.versions.filter((version) => !version.archived)), (id) => ({ patch: { versionIds: [Number(id)] } }))}
      {config.security.length > 0 ? menu('prj.field.security', [{ id: NONE, label: t('prj.security.everyone') }, ...named(config.security)], (id) => ({ patch: { securityId: id === NONE ? null : Number(id) } })) : null}
      <BulkMore config={config} people={people} project={project} projects={projects} canPlace={canPlace} onRun={(change) => void run(change)} onAsk={setAsked} />
      {may(project, 'remove') ? <Button variant="danger" onPress={() => setAsked({ change: { delete: true }, what: t('prj.bulk.deleteWarning') })}>{t('prj.delete')}</Button> : null}
      <Button variant="text" onPress={onNone}>{t('prj.list.selectNone')}</Button>
      {asked ? <Confirm asked={asked} count={ids.length} onYes={() => void run(asked.change)} onClose={() => setAsked(null)} /> : null}
    </Row>
  )
}
