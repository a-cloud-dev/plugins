import { Button, List, ListItem, MultiSelectField, Row, Section, Select, Stack, Text, useState } from '@a-cloud/ui'
import { statusSignal, useText } from './model.ts'
import type { SettingsProps } from './settings.tsx'
import type { Gate } from './types.ts'

const WHO = ['member', 'assignee', 'reporter', 'admin']
const ASSIGN = ['', 'me', 'reporter', 'nobody']
const NEEDS = ['assignee', 'description', 'labels', 'parent', 'points', 'dueDate', 'originalEstimate', 'components', 'fixVersions', 'worklog', 'children']
const OPEN: Gate = { who: 'member', needs: [], assign: '' }

const assignKey = (id: string) => `prj.step.assign.${id === '' ? 'same' : id}`

type StepsProps = Pick<SettingsProps, 'config' | 'change'> & { typeId: number | null }

export function Steps({ config, change, typeId }: StepsProps) {
  const t = useText()
  const ways = config.transitions.filter((transition) => transition.typeId === typeId)
  const [opened, setOpened] = useState<number | null>(null)
  const needs = [...NEEDS.map((id) => ({ value: id, label: t(`prj.step.need.${id}`) })), ...config.fields.map((field) => ({ value: `field:${field.id}`, label: field.name }))]
  const nameOf = (id: number | null) => config.statuses.find((status) => status.id === id)?.name ?? t('prj.settings.anyStatus')
  const describe = (gate: Gate) =>
    [
      gate.who === 'member' ? '' : t(`prj.step.who.${gate.who}`),
      gate.needs.length === 0 ? '' : t('prj.step.needs', { list: gate.needs.map((id) => needs.find((need) => need.value === id)?.label ?? '').filter(Boolean).join(', ') }),
      gate.assign === '' ? '' : t(assignKey(gate.assign)),
    ]
      .filter(Boolean)
      .join(' · ')
  if (ways.length === 0) return null
  const chosen = ways.find((transition) => transition.id === opened)
  const gate = chosen?.gate ?? OPEN
  const set = (changes: Partial<Gate>) => void change({ action: 'setGate', id: opened, gate: { ...gate, ...changes } })
  return (
    <Section title={t('prj.step.title')} hint={t('prj.step.hint')}>
      {chosen ? (
        <Stack gap={3}>
          <Text>{`${nameOf(chosen.fromStatusId)} → ${nameOf(chosen.toStatusId)}`}</Text>
          <Select label={t('prj.step.who')} value={gate.who} options={WHO.map((id) => ({ value: id, label: t(`prj.step.who.${id}`) }))} onChange={(who) => set({ who })} />
          <MultiSelectField label={t('prj.step.need')} values={gate.needs} options={needs} onChange={(values) => set({ needs: values })} />
          <Select label={t('prj.step.assign')} value={gate.assign} options={ASSIGN.map((id) => ({ value: id, label: t(assignKey(id)) }))} onChange={(assign) => set({ assign })} />
          <Row><Button variant="outlined" onPress={() => setOpened(null)}>{t('prj.close')}</Button></Row>
        </Stack>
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
