import { List, Section, useState } from '@a-cloud/ui'
import { ListItem } from './fitting.tsx'
import { statusSignal, useText } from './model.ts'
import { shown } from './rules.ts'
import { shapeField } from './step-shapes.tsx'
import type { SettingsProps } from './settings.tsx'
import { assignKey, NEEDS, OPEN, StepEditor } from './step-editor.tsx'
import type { Gate } from './types.ts'

type StepsProps = Pick<SettingsProps, 'project' | 'config' | 'people' | 'change'> & { typeId: number | null }

export function Steps({ project, config, people, change, typeId }: StepsProps) {
  const t = useText()
  const ways = config.transitions.filter((transition) => transition.typeId === typeId)
  const [opened, setOpened] = useState<number | null>(null)
  const needs = [...NEEDS.map((id) => ({ value: id, label: t(`prj.step.need.${id}`) })), ...config.fields.map((field) => ({ value: `field:${field.id}`, label: field.name }))]
  const nameOf = (id: number | null) => config.statuses.find((status) => status.id === id)?.name ?? t('prj.settings.anyStatus')
  const namesOf = (ids: string[]) => ids.map((id) => people.find((person) => person.id === id)?.name ?? t('prj.deletedUser')).join(', ')
  const describe = (kept: Gate) => {
    const gate = { ...OPEN, ...kept }
    return [
      gate.who === 'member' ? '' : gate.who === 'people' ? t('prj.step.only', { names: namesOf(gate.people) }) : t(`prj.step.who.${gate.who}`),
      gate.except === '' ? '' : t(`prj.step.except.${gate.except}`),
      gate.query,
      ...gate.shapes.map((shape) => `${shapeField(shape.field, config.fields, t)} ~ ${shape.pattern}`),
      gate.needs.length === 0 ? '' : t('prj.step.needs', { list: gate.needs.map((id) => needs.find((need) => need.value === id)?.label ?? '').filter(Boolean).join(', ') }),
      gate.assign === '' ? '' : t(assignKey(gate.assign)),
      ...gate.actions.map((action) => shown(action, config, people, t)),
    ]
      .filter(Boolean)
      .join(' · ')
      .slice(0, 300)
  }
  if (ways.length === 0) return null
  const chosen = ways.find((transition) => transition.id === opened)
  const save = async (gate: Gate) => {
    const isKept = await change({ action: 'setGate', id: opened, gate })
    if (isKept) setOpened(null)
    return isKept
  }
  return (
    <Section title={t('prj.step.title')} hint={t('prj.step.hint')}>
      {chosen ? (
        <StepEditor key={chosen.id} title={`${nameOf(chosen.fromStatusId)} → ${nameOf(chosen.toStatusId)}`} start={chosen.gate} projectKey={project.key} config={config} people={people} needs={needs} onSave={save} onClose={() => setOpened(null)} />
      ) : (
        <List label={t('prj.step.title')}>
          {ways.map((transition) => (
            <ListItem
              key={transition.id}
              title={`${nameOf(transition.fromStatusId)} → ${nameOf(transition.toStatusId)}`}
              description={transition.gate ? describe(transition.gate) : undefined}
              leading={[{ kind: 'icon', icon: transition.gate ? 'lock' : 'check', label: t('prj.step.title'), signal: statusSignal(config.statuses.find((status) => status.id === transition.toStatusId), config.statuses) }]}
              onPress={() => setOpened(transition.id)}
            />
          ))}
        </List>
      )}
    </Section>
  )
}
