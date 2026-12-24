import { Button, Form, IconButton, MultiSelectField, Row, SearchField, Section, Select, Stack, Switch, Text, TextField, ToggleChip, useState } from '@a-cloud/ui'
import { nameOfDay, useText, WEEK } from './model.ts'
import { RuleFits } from './rule-fits.tsx'
import { GIVEN, RuleGiven } from './rule-given.tsx'
import { RuleWeb } from './rule-web.tsx'
import { ACTIONS, choicesOf, EVENTS, FIELDS, firstOf, isDays, isReady, PLAIN, SCOPES, step as made, WRITTEN, type Draft } from './rules.ts'
import type { Config, Person, ProjectView, RuleAction, RuleStep } from './types.ts'

const MOST = 10
const LONG = ['comment', 'describe']
const TALL = [...LONG, 'web', 'create']
const WORDS = ['key', 'summary', 'description', 'project', 'status', 'type', 'priority', 'assignee', 'reporter', 'initiator', 'start', 'due', 'points', 'labels', 'components', 'versions', 'resolution', 'sprint', 'parent', 'today', 'rule'].map((word) => `{${word}}`).join(', ')

type Known = { config: Config; people: Person[]; servers: string[] }

function ActionRow({ action, config, people, servers, onChange, onDrop }: Known & { action: RuleAction; onChange: (action: RuleAction) => void; onDrop?: () => void }) {
  const t = useText()
  const choices = choicesOf(action.kind, config, people, t)
  const pick = (kind: string) => onChange({ kind, argument: firstOf(kind, choicesOf(kind, config, people, t), config) })
  const type = (argument: string) => onChange({ ...action, argument })
  const which = <Select compact label={t('prj.rule.action')} value={action.kind} options={ACTIONS.map((id) => ({ value: id, label: t(`prj.rule.${id}`) }))} onChange={pick} />
  const drop = onDrop ? <IconButton icon="trash" label={`${t('prj.delete')}: ${t(`prj.rule.${action.kind}`)}`} onPress={onDrop} /> : null
  const part = action.kind === 'web' ? <RuleWeb argument={action.argument} servers={servers} onChange={type} /> : GIVEN.includes(action.kind) ? (
    <RuleGiven kind={action.kind} argument={action.argument} config={config} people={people} onChange={type} />
  ) : PLAIN.includes(action.kind) ? null : choices ? (
    <Select compact label={t('prj.rule.argument')} value={action.argument} options={choices} onChange={type} />
  ) : (
    <TextField label={t(isDays(action.kind) ? 'prj.rule.dueDays' : 'prj.rule.argument')} multiline={LONG.includes(action.kind)} maxLength={1000} value={action.argument} onChange={type} />
  )
  if (TALL.includes(action.kind)) {
    return (
      <Stack gap={2}>
        <Row gap={2}>
          {which}
          {drop}
        </Row>
        {part}
      </Stack>
    )
  }
  return (
    <Row gap={2} wrap>
      {which}
      {part}
      {drop}
    </Row>
  )
}

function StepPart({ step, isFirst, isOnly, onChange, onDrop, ...known }: Known & { step: RuleStep; isFirst: boolean; isOnly: boolean; onChange: (step: RuleStep) => void; onDrop: () => void }) {
  const t = useText()
  const put = (at: number, action?: RuleAction) => onChange({ ...step, actions: step.actions.flatMap((one, index) => (index === at ? (action ? [action] : []) : [one])) })
  const hasCondition = !isOnly || step.scope !== 'issue' || step.query !== ''
  const usesText = step.actions.some((one) => WRITTEN.includes(one.kind))
  return (
    <Section title={t(step.otherwise ? 'prj.rule.otherwise' : 'prj.rule.then')}>
      <Stack gap={3}>
        <Row gap={2}>
          <Select compact label={t('prj.rule.scope')} value={step.scope} options={SCOPES.map((id) => ({ value: id, label: t(`prj.rule.scope.${id}`) }))} onChange={(scope) => onChange({ ...step, scope })} />
          {hasCondition ? <SearchField label={t('prj.rule.onlyIf')} placeholder={`${t('prj.rule.onlyIf')}: priority = Highest`} value={step.query} onChange={(query) => onChange({ ...step, query })} /> : null}
        </Row>
        {step.actions.map((action, at) => (
          <ActionRow key={at} {...known} action={action} onChange={(next) => put(at, next)} onDrop={step.actions.length > 1 ? () => put(at) : undefined} />
        ))}
        {usesText ? <Text tone="muted" size="small">{t('prj.rule.words', { list: WORDS })}</Text> : null}
        <Row gap={2}>
          <Button variant="text" disabled={step.actions.length >= MOST} onPress={() => onChange({ ...step, actions: [...step.actions, { kind: 'label', argument: '' }] })}>{t('prj.rule.addAction')}</Button>
          {isFirst ? null : <Button variant="text" onPress={onDrop}>{t('prj.rule.dropStep')}</Button>}
        </Row>
      </Stack>
    </Section>
  )
}

function OnDays({ days, onChange }: { days: number[]; onChange: (days: number[]) => void }) {
  const t = useText()
  const chosen = days.length === 0 ? WEEK : days
  const toggle = (day: number, on: boolean) => {
    const next = on ? [...chosen, day] : chosen.filter((entry) => entry !== day)
    if (next.length > 0) onChange(next.length === WEEK.length ? [] : next)
  }
  return (
    <Row gap={2} wrap>
      {WEEK.map((day) => <ToggleChip key={day} label={nameOfDay(day, t)} pressed={chosen.includes(day)} onChange={(on) => toggle(day, on)} />)}
    </Row>
  )
}

export function RuleEditor({ projectKey, start, config, people, servers, others, onSave, onClose }: Known & { projectKey: string; start: Draft; others: ProjectView[]; onSave: (rule: Draft) => Promise<boolean>; onClose: () => void }) {
  const t = useText()
  const [draft, setDraft] = useState(start)
  const [busy, setBusy] = useState(false)
  const set = (changes: Partial<Draft>) => setDraft((old) => ({ ...old, ...changes }))
  const put = (at: number, next?: RuleStep) => {
    const steps = draft.steps.flatMap((one, index) => (index === at ? (next ? [next] : []) : [one]))
    set({ steps: steps.map((one, index) => (index === 0 ? { ...one, otherwise: false } : one)) })
  }
  const add = (kind: string) => set({ steps: [...draft.steps, made([{ kind: 'label', argument: '' }], { otherwise: kind === 'otherwise' })] })
  const reachable = [...others.map(({ id, name, key }) => ({ value: String(id), label: `${name} (${key})` })), ...start.projects.filter((id) => others.every((one) => one.id !== id)).map((id) => ({ value: String(id), label: t('prj.rule.hiddenProject') }))]
  const submit = async () => {
    setBusy(true)
    if (await onSave(draft)) onClose()
    else setBusy(false)
  }
  return (
    <Form label={t(draft.id === undefined ? 'prj.rule.new' : 'prj.rule.change')} onSubmit={() => void submit()}>
      <Stack gap={4}>
        <TextField label={t('prj.rule.name')} required autoFocus maxLength={100} value={draft.name} onChange={(name) => set({ name })} />
        <Row gap={2} wrap>
          <Select label={t('prj.rule.event')} value={draft.event} options={EVENTS.map((id) => ({ value: id, label: t(`prj.rule.${id}`) }))} onChange={(event) => set({ event, toStatusId: null, field: null, days: [] })} />
          {draft.event === 'moved' ? (
            <Select label={t('prj.rule.status')} value={String(draft.toStatusId ?? '')} options={[{ value: '', label: t('prj.rule.anyStatus') }, ...config.statuses.map((status) => ({ value: String(status.id), label: status.name }))]} onChange={(status) => set({ toStatusId: status === '' ? null : Number(status) })} />
          ) : null}
          {draft.event === 'edited' ? (
            <Select label={t('prj.rule.field')} value={draft.field ?? ''} options={[{ value: '', label: t('prj.rule.anyField') }, ...FIELDS.map((id) => ({ value: id, label: t(`prj.activity.field.${id}`) }))]} onChange={(field) => set({ field: field === '' ? null : field })} />
          ) : null}
        </Row>
        {draft.event === 'daily' ? <OnDays days={draft.days} onChange={(days) => set({ days })} /> : null}
        {draft.event === 'manual' ? <Text tone="muted" size="small">{t('prj.rule.manualHint')}</Text> : null}
        <TextField label={t('prj.rule.onlyIf')} placeholder="type = Bug AND assignee is empty" hint={t('prj.rule.onlyIfHint')} maxLength={1000} value={draft.query} onChange={(query) => set({ query })} />
        <RuleFits projectKey={projectKey} query={draft.query} />
        {reachable.length === 0 ? null : (
          <MultiSelectField label={t('prj.rule.projects')} options={reachable} values={draft.projects.map(String)} onChange={(ids) => set({ projects: ids.map(Number) })} />
        )}
        {draft.projects.length === 0 ? null : <Text tone="muted" size="small">{t('prj.rule.projectsHint')}</Text>}
        {draft.steps.map((step, at) => <StepPart key={at} step={step} isFirst={at === 0} isOnly={draft.steps.length === 1} config={config} people={people} servers={servers} onChange={(next) => put(at, next)} onDrop={() => put(at)} />)}
        <Row gap={2} wrap>
          {['otherwise', 'then'].map((id) => <Button key={id} variant="outlined" disabled={draft.steps.length >= MOST} onPress={() => add(id)}>{t(`prj.rule.add.${id}`)}</Button>)}
          <Switch label={t('prj.rule.enabled')} checked={draft.enabled} onChange={(enabled) => set({ enabled })} />
        </Row>
        <Row gap={2}>
          <Button type="submit" variant="filled" disabled={busy || !isReady(draft)}>{t('prj.save')}</Button>
          <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
        </Row>
      </Stack>
    </Form>
  )
}
