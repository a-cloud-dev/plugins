import { Dialog, Form, Menu, Select, SelectionBar, Text, useState, type ComponentProps } from '@a-cloud/ui'
import { AskName, Buttons } from './ask.tsx'
import type { Changing } from './changing.tsx'
import { usePlural, useText } from './model.ts'
import type { Change } from './moving.ts'
import type { IssueRow, ProjectView } from './types.ts'

const MANY = 12
const LONGEST_LABEL = 50

type Item = ComponentProps<'Menu'>['items'][number]

export type Chosen = { ids: number[]; issues: readonly IssueRow[]; changing: Changing; onNone: () => void; resting?: ComponentProps<'Stack'>['children'] }

type ChosenBarProps = Chosen & { extra?: Item[]; targets: ProjectView[]; mayRemove: boolean; onExtra?: (id: string) => void; children: ComponentProps<'SelectionBar'>['children'] }

function Relocate({ projects, onChoose, onClose }: { projects: ProjectView[]; onChoose: (key: string) => void; onClose: () => void }) {
  const t = useText()
  const [key, setKey] = useState(projects[0]?.key ?? '')
  return (
    <Dialog title={t('prj.bulk.relocate')} open onClose={onClose}>
      <Form onSubmit={() => onChoose(key)}>
        <Select label={t('prj.field.project')} search={projects.length > MANY} value={key} options={projects.map((project) => ({ value: project.key, label: `${project.name} (${project.key})` }))} onChange={setKey} />
        <Text tone="muted">{t('prj.bulk.relocateHint')}</Text>
        <Buttons label={t('prj.bulk.relocateNow')} disabled={key === ''} onClose={onClose} />
      </Form>
    </Dialog>
  )
}

function useMore({ extra = [], targets, mayRemove }: Pick<ChosenBarProps, 'extra' | 'targets' | 'mayRemove'>): Item[] {
  const t = useText()
  return [
    ...extra,
    { id: 'addLabel', label: t('prj.bulk.addLabel'), icon: 'tag' },
    { id: 'removeLabel', label: t('prj.bulk.removeLabel'), icon: 'close' },
    { id: 'watch', label: t('prj.bulk.watch'), icon: 'eye' },
    { id: 'unwatch', label: t('prj.bulk.unwatch'), icon: 'eye' },
    ...(targets.length > 0 ? [{ id: 'relocate', label: t('prj.bulk.relocate'), icon: 'open' } as const] : []),
    ...(mayRemove ? [{ id: 'delete', label: t('prj.delete'), icon: 'trash', danger: true, separator: true } as const] : []),
  ]
}

export function ChosenBar({ ids, issues, changing, onNone, resting, extra = [], targets, mayRemove, onExtra, children }: ChosenBarProps) {
  const t = useText()
  const plural = usePlural()
  const [open, setOpen] = useState<string | null>(null)
  const items = useMore({ extra, targets, mayRemove })
  const close = () => setOpen(null)
  const run = (change: Change) => {
    close()
    void changing.run([{ ids, change }], issues)
  }
  const choose = (id: string) => {
    if (id === 'watch' || id === 'unwatch') return run({ watch: id === 'watch' })
    if (extra.some((item) => item.id === id)) return onExtra?.(id)
    setOpen(id)
  }
  const label = (typed: string) => {
    const name = typed.replace(/\s+/g, '-')
    run(open === 'addLabel' ? { addLabel: name } : { removeLabel: name })
  }
  return (
    <>
      <SelectionBar count={ids.length} onClear={onNone} resting={resting}>
        {ids.length === 0 ? null : changing.running === null ? children : <Text>{changing.running}</Text>}
        {ids.length > 0 && changing.running === null ? <Menu label={t('prj.more')} icon="more" items={items} onChoose={choose} /> : null}
      </SelectionBar>
      {open === 'relocate' ? <Relocate projects={targets} onChoose={(project) => run({ project })} onClose={close} /> : null}
      {open === 'addLabel' || open === 'removeLabel' ? <AskName title={t(`prj.bulk.${open}`)} label={t('prj.bulk.label')} save={t('prj.bulk.apply')} most={LONGEST_LABEL} onSave={label} onClose={close} /> : null}
      {open === 'delete' ? (
        <Dialog title={plural('prj.bulk.delete', ids.length)} description={t('prj.bulk.deleteWarning')} open onClose={close}>
          <Buttons label={t('prj.delete')} danger onYes={() => run({ delete: true })} onClose={close} />
        </Dialog>
      ) : null}
    </>
  )
}
