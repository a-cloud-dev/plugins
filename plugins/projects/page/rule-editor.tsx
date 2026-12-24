import { Button, Form, IconButton, MultiSelectField, Row, SearchField, Section, Select, Stack, Switch, Text, TextField, useState } from '@a-cloud/ui'
import { useText } from './model.ts'
import { RuleFits } from './rule-fits.tsx'
import { RuleWeb } from './rule-web.tsx'
import { ACTIONS, choicesOf, EVENTS, FIELDS, firstOf, isReady, PLAIN, SCOPES, step as made, type Draft } from './rules.ts'
import type { Config, Person, ProjectView, RuleAction, RuleStep } from './types.ts'

const MOST = 10

type Known = { config: Config; people: Person[]; servers: string[] }

function ActionRow({ action, config, people, servers, onChange, onDrop }: Known & { action: RuleAction; onChange: (action: RuleAction) => void; onDrop?: () => void }) {
  const t = useText()
  const choices = choicesOf(action.kind, config, people, t)
  const pick = (kind: string) => onChange({ kind, argument: firstOf(kind, choicesOf(kind, config, people, t)) })
  const type = (argument: string) => onChange({ ...action, argument })
  return (
    <Row gap={2}>
      <Select compact label={t('prj.rule.action')} value={action.kind} options={ACTIONS.map((id) => ({ value: id, label: t(`prj.rule.${id}`) }))} onChange={pick} />
      {action.kind === 'web' ? <RuleWeb argument={action.argument} servers={servers} onChange={type} /> : PLAIN.includes(action.kind) ? null : choices ? (
        <Select compact label={t('prj.rule.argument')} value={action.argument} options={choices} onChange={type} />
      ) : (
        <TextField label={t(action.kind === 'due' ? 'prj.rule.dueDays' : 'prj.rule.argument')} maxLength={1000} value={action.argument} onChange={type} />
      )}
      {onDrop ? <IconButton icon="trash" label={`${t('prj.delete')}: ${t(`prj.rule.${action.kind}`)}`} onPress={onDrop} /> : null}
    </Row>
  )
}

function StepPart({ step, isFirst, isOnly, onChange, onDrop, ...known }: Known & { step: RuleStep; isFirst: boolean; isOnly: boolean; onChange: (step: RuleStep) => void; onDrop: () => void }) {
  const t = useText()
  const put = (at: number, action?: RuleAction) => onChange({ ...step, actions: step.actions.flatMap((one, index) => (index === at ? (action ? [action] : []) : [one])) })
  const hasCondition = !isOnly || step.scope !== 'issue' || step.query !== ''
  const usesText = step.actions.some((one) => ['comment', 'subtask', 'web'].includes(one.kind))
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
        {usesText ? <Text tone="muted" size="small">{t('prj.rule.words')}</Text> : null}
        <Row gap={2}>
          <Button variant="text" disabled={step.actions.length >= MOST} onPress={() => onChange({ ...step, actions: [...step.actions, { kind: 'label', argument: '' }] })}>{t('prj.rule.addAction')}</Button>
          {isFirst ? null : <Button variant="text" onPress={onDrop}>{t('prj.rule.dropStep')}</Button>}
        </Row>
      </Stack>
    </Section>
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
          <Select label={t('prj.rule.event')} value={draft.event} options={EVENTS.map((id) => ({ value: id, label: t(`prj.rule.${id}`) }))} onChange={(event) => set({ event, toStatusId: null, field: null })} />
          {draft.event === 'moved' ? (
            <Select label={t('prj.rule.status')} value={String(draft.toStatusId ?? '')} options={[{ value: '', label: t('prj.rule.anyStatus') }, ...config.statuses.map((status) => ({ value: String(status.id), label: status.name }))]} onChange={(status) => set({ toStatusId: status === '' ? null : Number(status) })} />
          ) : null}
          {draft.event === 'edited' ? (
            <Select label={t('prj.rule.field')} value={draft.field ?? ''} options={[{ value: '', label: t('prj.rule.anyField') }, ...FIELDS.map((id) => ({ value: id, label: t(`prj.activity.field.${id}`) }))]} onChange={(field) => set({ field: field === '' ? null : field })} />
          ) : null}
        </Row>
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
