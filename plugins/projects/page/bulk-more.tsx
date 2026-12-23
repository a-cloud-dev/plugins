import { Dialog, Form, Menu, Select, Text, useState, type IconName } from '@a-cloud/ui'
import { AskName, Buttons } from './ask.tsx'
import { BulkFields } from './bulk-fields.tsx'
import { may, ROLE, useText } from './model.ts'
import type { Change } from './moving.ts'
import type { Config, Person, ProjectView } from './types.ts'

export type Asked = { change: Change; what: string }

type MoreProps = { config: Config; people: Person[]; project: ProjectView; projects: ProjectView[]; canPlace: boolean; onRun: (change: Change) => void; onAsk: (asked: Asked) => void }

export function Relocate({ projects, onChoose, onClose }: { projects: ProjectView[]; onChoose: (key: string) => void; onClose: () => void }) {
  const t = useText()
  const [key, setKey] = useState(projects[0]?.key ?? '')
  return (
    <Dialog title={t('prj.bulk.relocate')} open onClose={onClose}>
      <Form onSubmit={() => onChoose(key)}>
        <Select label={t('prj.field.project')} search={projects.length > 12} value={key} options={projects.map((project) => ({ value: project.key, label: `${project.name} (${project.key})` }))} onChange={setKey} />
        <Text tone="muted">{t('prj.bulk.relocateHint')}</Text>
        <Buttons label={t('prj.bulk.relocateNow')} disabled={key === ''} onClose={onClose} />
      </Form>
    </Dialog>
  )
}

export function BulkMore({ config, people, project, projects, canPlace, onRun, onAsk }: MoreProps) {
  const t = useText()
  const [open, setOpen] = useState<'fields' | 'addLabel' | 'removeLabel' | 'relocate' | null>(null)
  const others = projects.filter((entry) => entry.id !== project.id && !entry.archived && entry.role >= ROLE.member)
  const items: { id: string; label: string; icon: IconName }[] = [
    { id: 'fields', label: t('prj.bulk.fields'), icon: 'edit' },
    { id: 'addLabel', label: t('prj.bulk.addLabel'), icon: 'tag' },
    { id: 'removeLabel', label: t('prj.bulk.removeLabel'), icon: 'close' },
    ...(canPlace ? [{ id: 'top', label: t('prj.bulk.place.top'), icon: 'list' as const }, { id: 'bottom', label: t('prj.bulk.place.bottom'), icon: 'list' as const }] : []),
    { id: 'watch', label: t('prj.bulk.watch'), icon: 'eye' },
    { id: 'unwatch', label: t('prj.bulk.unwatch'), icon: 'eye' },
    ...(others.length > 0 ? [{ id: 'relocate', label: t('prj.bulk.relocate'), icon: 'open' as const }] : []),
    ...(may(project, 'archive') ? [{ id: 'archive', label: t('prj.issue.archive'), icon: 'package' as const }] : []),
  ]
  const choose = (id: string) => {
    if (id === 'top' || id === 'bottom') onRun({ place: id })
    else if (id === 'watch' || id === 'unwatch') onRun({ watch: id === 'watch' })
    else if (id === 'archive') onAsk({ change: { patch: { archived: true } }, what: t('prj.issue.archiveHint') })
    else setOpen(id as typeof open)
  }
  const run = (change: Change) => {
    setOpen(null)
    onRun(change)
  }
  const label = (typed: string) => {
    const name = typed.replace(/\s+/g, '-')
    run(open === 'addLabel' ? { addLabel: name } : { removeLabel: name })
  }
  return (
    <>
      <Menu label={t('prj.more')} icon="more" items={items} onChoose={choose} />
      {open === 'fields' ? <BulkFields config={config} people={people} scrum={project.kind === 'scrum'} onApply={run} onClose={() => setOpen(null)} /> : null}
      {open === 'relocate' ? <Relocate projects={others} onChoose={(key) => run({ project: key })} onClose={() => setOpen(null)} /> : null}
      {open === 'addLabel' || open === 'removeLabel' ? <AskName title={t(`prj.bulk.${open}`)} label={t('prj.bulk.label')} save={t('prj.bulk.apply')} most={50} onSave={label} onClose={() => setOpen(null)} /> : null}
    </>
  )
}
