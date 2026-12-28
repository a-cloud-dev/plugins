import { Button, Callout, List, Row, Section, Stack, Text, Toast, useShared, useState } from '@a-cloud/ui'
import { issueAddress } from './address.ts'
import { useOneCall, useRefusal } from './act.ts'
import { ListItem } from './fitting.tsx'
import { post, put, remove } from './generated.ts'
import { dateTime, ROLE, useText } from './model.ts'
import { OpenedAddress, type Opening } from './opened-address.tsx'
import { RuleEditor } from './rule-editor.tsx'
import { BY_THE_CLOCK, describe, EMPTY, templates, type Draft } from './rules.ts'
import type { SettingsProps } from './settings.tsx'
import { useSure } from './sure.tsx'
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
            {...(run.gone ? {} : { to: issueAddress(projectKey, run.key) })}
            title={`${run.key}  ${rules.find((rule) => rule.id === run.ruleId)?.name ?? ''}`}
            description={[dateTime(run.at, t), detail(run)].filter(Boolean).join(' · ')}
            trailing={[{ kind: 'chip', label: t(`prj.rule.outcome.${run.outcome}`), signal: SIGNALS[run.outcome] }]}
          />
        ))}
      </List>
    </Section>
  )
}

export function Automation({ project, projects, config, rules, runs, people, servers, send }: SettingsProps) {
  const t = useText()
  const [draft, setDraft] = useShared<Draft | null>(`rule.${project.id}`, null)
  const [started, setStarted] = useState('')
  const { ask, question } = useSure()
  const [choosing, setChoosing] = useState(false)
  const call = useOneCall()
  const refusal = useRefusal()
  const [error, setError] = useState('')
  const [opened, setOpened] = useState<(Opening & { name: string }) | null>(null)
  const ready = templates(config, t)
  const save = ({ id, home: _, ...rule }: Draft & { home?: string | null }) => (id === undefined ? send('post', post(`/${project.key}/rules`), { rule }) : send('put', put(`/rules/${id}`), { rule }))
  const start = (id: string) => {
    setChoosing(false)
    setDraft({ ...EMPTY, ...(ready[id] ?? {}), name: ready[id] ? t(`prj.rule.template.${id}`) : '' })
  }
  const others = projects.filter((one) => one.id !== project.id && !one.archived && one.role >= ROLE.admin)
  const drop = (rule: Rule) => ask({ title: `${t('prj.delete')}: ${rule.name}`, body: t('prj.sure.rule'), run: () => void send('delete', remove(`/rules/${rule.id}`)) })
  const startNow = async (rule: Rule) => setStarted((await send('post', post(`/rules/${rule.id}/run`))) ? rule.name : '')
  const copy = ({ id: _, home: __, ...rule }: Rule) => setDraft({ ...rule, name: t('prj.rule.copyOf', { name: rule.name }).slice(0, 100), projects: [] })
  const open = async (rule: Rule) => {
    const { data, errors } = await call('post', post(`/rules/${rule.id}/address`), {})
    const refused = refusal(errors) ?? ''
    setError(refused)
    if (refused === '') setOpened({ name: rule.name, ...(data as Opening) })
  }
  const act = (rule: Rule, id: string) => {
    if (id === 'leave') void send('delete', remove(`/rules/${rule.id}/projects/${project.key}`))
    if (id === 'drop') drop(rule)
    if (id === 'run') void startNow(rule)
    if (id === 'copy') copy(rule)
    if (id === 'address') void open(rule)
    if (id === 'switch') void save({ ...rule, enabled: !rule.enabled })
  }
  if (draft !== null) return <RuleEditor place={`rule:${project.id}`} projectKey={project.key} start={draft} config={config} people={people} servers={servers} others={others} onSave={save} onClose={() => setDraft(null)} />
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
                    ...(rule.enabled && BY_THE_CLOCK.includes(rule.event) ? [{ id: 'run', icon: 'play' as const, label: `${t('prj.rule.runNow')}: ${rule.name}` }] : []),
                    ...(rule.event === 'called' ? [{ id: 'address', icon: 'link' as const, label: `${t('prj.code.renew')}: ${rule.name}` }] : []),
                    { id: 'copy', icon: 'copy', label: `${t('prj.rule.copy')}: ${rule.name}` },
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
      {question}
      {error === '' ? null : <Callout tone="danger">{error}</Callout>}
      {opened ? <OpenedAddress title={opened.name} steps={t('prj.rule.calledSteps')} opened={opened} onClose={() => setOpened(null)} /> : null}
      {started === '' ? null : <Toast message={t('prj.rule.started', { name: started })} />}
      <Runs runs={runs} rules={rules} projectKey={project.key} />
    </Stack>
  )
}
