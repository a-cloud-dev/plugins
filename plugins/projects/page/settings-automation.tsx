import { Button, Form, List, ListItem, Row, Section, Select, Stack, TextField, useState } from '@a-cloud/ui'
import { post, remove } from './generated.ts'
import { PRIORITIES, priorityOf, useText } from './model.ts'
import type { SettingsProps } from './settings.tsx'
import type { Rule } from './types.ts'

const EVENTS = ['created', 'moved']
const ACTIONS = ['assign', 'priority', 'label', 'comment']
const EMPTY = { name: '', event: 'created', status: '', action: 'label', argument: '' }

function useDescription({ config, people }: SettingsProps) {
  const t = useText()
  return (rule: Rule) => {
    const status = config.statuses.find((entry) => entry.id === rule.toStatusId)?.name ?? t('prj.rule.anyStatus')
    const event = rule.event === 'created' ? t('prj.rule.created') : `${t('prj.rule.moved')}: ${status}`
    const values: Record<string, string> = {
      assign: people.find((person) => person.id === rule.argument)?.name ?? t('prj.deletedUser'),
      priority: t(priorityOf(Number(rule.argument)).key),
    }
    return t('prj.rule.summary', { event, action: t(`prj.rule.${rule.action}`), argument: values[rule.action] ?? rule.argument }).slice(0, 500)
  }
}

export function Automation(props: SettingsProps) {
  const t = useText()
  const { project, config, rules, people, send } = props
  const describe = useDescription(props)
  const [draft, setDraft] = useState(EMPTY)
  const set = (changes: Partial<typeof EMPTY>) => setDraft({ ...draft, ...changes })
  const submit = async () => {
    const { name, event, status, action, argument } = draft
    const rule = { name, event, action, argument, toStatusId: event === 'moved' && status !== '' ? Number(status) : null }
    if (await send('post', post(`/${project.key}/rules`), { rule })) setDraft({ ...EMPTY, event, action })
  }
  const choices: Record<string, { value: string; label: string }[]> = {
    assign: people.map((person) => ({ value: person.id, label: person.name })),
    priority: PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key) })),
  }
  const options = choices[draft.action]
  return (
    <Section title={t('prj.settings.rules')} hint={t('prj.settings.rulesHint')}>
      <Stack gap={4}>
        <List label={t('prj.settings.rules')} empty={t('prj.rule.none')}>
          {rules.map((rule) => (
            <ListItem key={rule.id} title={rule.name} description={describe(rule)} leading={[{ kind: 'icon', icon: 'bolt', label: t('prj.settings.rules'), signal: 'amber' }]} actions={[{ id: 'drop', icon: 'trash', label: `${t('prj.delete')}: ${rule.name}`, danger: true }]} onAction={() => void send('delete', remove(`/rules/${rule.id}`))} />
          ))}
        </List>
        <Form label={t('prj.rule.new')} onSubmit={() => void submit()}>
          <TextField label={t('prj.rule.name')} required maxLength={100} value={draft.name} onChange={(name) => set({ name })} />
          <Select label={t('prj.rule.event')} value={draft.event} options={EVENTS.map((id) => ({ value: id, label: t(`prj.rule.${id}`) }))} onChange={(event) => set({ event })} />
          {draft.event === 'moved' ? <Select label={t('prj.rule.status')} value={draft.status} options={[{ value: '', label: t('prj.rule.anyStatus') }, ...config.statuses.map((status) => ({ value: String(status.id), label: status.name }))]} onChange={(status) => set({ status })} /> : null}
          <Select label={t('prj.rule.action')} value={draft.action} options={ACTIONS.map((id) => ({ value: id, label: t(`prj.rule.${id}`) }))} onChange={(action) => set({ action, argument: '' })} />
          {options ? (
            <Select label={t('prj.rule.argument')} value={draft.argument} options={[{ value: '', label: '—' }, ...options]} onChange={(argument) => set({ argument })} />
          ) : (
            <TextField label={t('prj.rule.argument')} maxLength={1000} value={draft.argument} onChange={(argument) => set({ argument })} />
          )}
          <Row gap={2}>
            <Button type="submit" variant="outlined" disabled={draft.name.trim() === '' || draft.argument.trim() === ''}>{t('prj.rule.add')}</Button>
          </Row>
        </Form>
      </Stack>
    </Section>
  )
}
