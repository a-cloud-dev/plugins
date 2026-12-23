import { Button, Dialog, Menu, Row, Text, useCall, useState } from '@a-cloud/ui'
import { AskName, Buttons } from './ask.tsx'
import { useRefusal } from './act.ts'
import { post } from './generated.ts'
import { PRIORITIES, ROLE, usePlural, useText } from './model.ts'
import type { Config, Person, ProjectView } from './types.ts'

type Change = { statusId?: number; sprintId?: number | null; addLabel?: string; delete?: boolean; place?: 'top' | 'bottom'; patch?: { priority?: number; assigneeId?: string | null; archived?: boolean; versionIds?: number[] } }

type Asked = { change: Change; what: string }

type BulkBarProps = { ids: number[]; project: ProjectView; config: Config; people: Person[]; canPlace?: boolean; onDone: (said: string) => void; onNone: () => void }

const NONE = 'none'
const AT_ONCE = 25

function Confirm({ asked, count, onYes, onClose }: { asked: Asked; count: number; onYes: () => void; onClose: () => void }) {
  const t = useText()
  const plural = usePlural()
  return (
    <Dialog title={t('prj.bulk.confirm')} description={plural('prj.bulk.preview', count)} open onClose={onClose}>
      <Text>{asked.what}</Text>
      <Buttons label={t(asked.change.delete ? 'prj.delete' : 'prj.bulk.apply')} danger={asked.change.delete === true} onYes={onYes} onClose={onClose} />
    </Dialog>
  )
}

export function BulkBar({ ids, project, config, people, canPlace, onDone, onNone }: BulkBarProps) {
  const t = useText()
  const call = useCall()
  const refusal = useRefusal()
  const [done, setDone] = useState<number | null>(null)
  const [asked, setAsked] = useState<Asked | null>(null)
  const [labelling, setLabelling] = useState(false)
  const run = async (change: Change) => {
    setAsked(null)
    const total = { changed: 0, failed: 0 }
    const sent = change.place === 'top' ? [...ids].reverse() : ids
    for (let at = 0; at < ids.length; at += AT_ONCE) {
      setDone(at)
      const { data, errors } = await call('post', post('/bulk'), { bulk: { ids: change.place === 'top' ? sent.slice(at, at + AT_ONCE).reverse() : sent.slice(at, at + AT_ONCE), ...change } })
      const result = data as { changed: number; failed: number } | undefined
      if (!result) return onDone(refusal(errors) ?? '')
      total.changed += result.changed
      total.failed += result.failed
    }
    onDone(t('prj.bulk.done', total))
  }
  const label = (typed: string) => {
    setLabelling(false)
    const addLabel = typed.replace(/\s+/g, '-')
    setAsked({ change: { addLabel }, what: `${t('prj.bulk.addLabel')} → ${addLabel}` })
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
      {menu('prj.field.versions', named(config.versions.filter((version) => !version.archived)), (id) => ({ patch: { versionIds: [Number(id)] } }))}
      {canPlace ? <Menu label={t('prj.bulk.place')} items={(['top', 'bottom'] as const).map((id) => ({ id, label: t(`prj.bulk.place.${id}`) }))} onChoose={(id) => void run({ place: id as 'top' | 'bottom' })} /> : null}
      <Button variant="outlined" onPress={() => setLabelling(true)}>{t('prj.bulk.addLabel')}</Button>
      {project.role >= ROLE.admin ? <Button variant="outlined" onPress={() => setAsked({ change: { patch: { archived: true } }, what: t('prj.issue.archiveHint') })}>{t('prj.issue.archive')}</Button> : null}
      {project.role >= ROLE.admin ? <Button variant="danger" onPress={() => setAsked({ change: { delete: true }, what: t('prj.bulk.deleteWarning') })}>{t('prj.delete')}</Button> : null}
      <Button variant="text" onPress={onNone}>{t('prj.list.selectNone')}</Button>
      {asked ? <Confirm asked={asked} count={ids.length} onYes={() => void run(asked.change)} onClose={() => setAsked(null)} /> : null}
      {labelling ? <AskName title={t('prj.bulk.addLabel')} label={t('prj.bulk.label')} save={t('prj.add')} most={50} onSave={label} onClose={() => setLabelling(false)} /> : null}
    </Row>
  )
}
