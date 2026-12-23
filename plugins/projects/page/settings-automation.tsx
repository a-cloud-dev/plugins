import { Button, List, ListItem, Row, Section, Stack, Text, useState } from '@a-cloud/ui'
import { issueAddress } from './address.ts'
import { post, put, remove } from './generated.ts'
import { dateTime, ROLE, useText } from './model.ts'
import { RuleEditor } from './rule-editor.tsx'
import { describe, EMPTY, templates, type Draft } from './rules.ts'
import type { SettingsProps } from './settings.tsx'
import type { Rule, RuleLine } from './types.ts'

const SIGNALS = { done: 'green', none: 'gray', failed: 'red' } as const

function Runs({ runs, rules, projectKey }: { runs: RuleLine[]; rules: Rule[]; projectKey: string }) {
  const t = useText()
  if (runs.length === 0) return null
  const detail = (run: RuleLine) => (run.outcome === 'done' ? run.detail.split(',').map((kind) => t(`prj.rule.${kind}`)).join(', ') : run.detail)
  return (
    <Section title={t('prj.rule.runs')} hint={t('prj.rule.runsHint')}>
      <List label={t('prj.rule.runs')}>
        {runs.map((run) => (
          <ListItem
            key={run.id}
            to={issueAddress(projectKey, run.key)}
            title={`${run.key}  ${rules.find((rule) => rule.id === run.ruleId)?.name ?? ''}`}
            description={[dateTime(run.at, t), detail(run)].filter(Boolean).join(' · ')}
            trailing={[{ kind: 'chip', label: t(`prj.rule.outcome.${run.outcome}`), signal: SIGNALS[run.outcome] }]}
          />
        ))}
      </List>
    </Section>
  )
}

export function Automation({ project, projects, config, rules, runs, people, send }: SettingsProps) {
  const t = useText()
  const [draft, setDraft] = useState<Draft | null>(null)
  const [choosing, setChoosing] = useState(false)
  const ready = templates(config)
  const save = ({ id, home: _, ...rule }: Draft & { home?: string | null }) => (id === undefined ? send('post', post(`/${project.key}/rules`), { rule }) : send('put', put(`/rules/${id}`), { rule }))
  const start = (id: string) => {
    setChoosing(false)
    setDraft({ ...EMPTY, ...(ready[id] ?? {}), name: ready[id] ? t(`prj.rule.template.${id}`) : '' })
  }
  const others = projects.filter((one) => one.id !== project.id && !one.archived && one.role >= ROLE.admin)
  const act = (rule: Rule, id: string) => void (id === 'leave' ? send('delete', remove(`/rules/${rule.id}/projects/${project.key}`)) : id === 'drop' ? send('delete', remove(`/rules/${rule.id}`)) : save({ ...rule, enabled: !rule.enabled }))
  if (draft !== null) return <RuleEditor start={draft} config={config} people={people} others={others} onSave={save} onClose={() => setDraft(null)} />
  const choice = (
    <List label={t('prj.rule.new')}>
      {[...Object.keys(ready), 'empty'].map((id) => <ListItem key={id} title={t(`prj.rule.template.${id}`)} leading={[{ kind: 'icon', icon: id === 'empty' ? 'plus' : 'bolt', label: t('prj.rule.new'), signal: id === 'empty' ? 'gray' : 'amber' }]} onPress={() => start(id)} />)}
    </List>
  )
  return (
    <Stack gap={6}>
      <Section title={t('prj.settings.rules')} hint={t('prj.settings.rulesHint')}>
        {rules.length === 0 ? (
          <Stack gap={3}>
            <Text>{t('prj.rule.noneBody')}</Text>
            {choice}
          </Stack>
        ) : (
          <Stack gap={2}>
            <List label={t('prj.settings.rules')}>
              {rules.map((rule) => (
                <ListItem
                  key={rule.id}
                  title={rule.name}
                  description={describe(rule, config, people, t)}
                  leading={[{ kind: 'icon', icon: 'bolt', label: t('prj.settings.rules'), signal: rule.enabled ? 'amber' : 'gray' }]}
                  trailing={rule.enabled ? [] : [{ kind: 'tag', label: t('prj.rule.off') }]}
                  actions={rule.home !== null ? [{ id: 'leave', icon: 'trash', label: `${t('prj.rule.leave')}: ${rule.name}`, danger: true }] : [
                    { id: 'switch', icon: rule.enabled ? 'close' : 'check', label: `${t(rule.enabled ? 'prj.rule.turnOff' : 'prj.rule.turnOn')}: ${rule.name}` },
                    { id: 'drop', icon: 'trash', label: `${t('prj.delete')}: ${rule.name}`, danger: true },
                  ]}
                  onPress={rule.home !== null ? undefined : () => setDraft(rule)}
                  onAction={(id) => act(rule, id)}
                />
              ))}
            </List>
            {choosing ? choice : <Row><Button variant="outlined" onPress={() => setChoosing(true)}>{t('prj.rule.new')}</Button></Row>}
          </Stack>
        )}
      </Section>
      <Runs runs={runs} rules={rules} projectKey={project.key} />
    </Stack>
  )
}
