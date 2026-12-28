import { Button, Form, MultiSelectField, Row, SearchField, Section, Select, Stack, Switch, Text, TextField, ToggleChip, useState } from '@a-cloud/ui'
import { nameOfDay, useText, WEEK } from './model.ts'
import { ActionRow, COMPUTED, COMPUTED_ALONE, WORDS, WORDS_ALONE, type Known } from './rule-action.tsx'
import { RuleFits } from './rule-fits.tsx'
import { countsDays, EVENTS, FIELDS, forEvent, hears, isAlone, isReady, scoped, scopesFor, step as made, TOGETHER, WRITTEN, type Draft, EMPTY, HOURS } from './rules.ts'
import type { ProjectView, RuleAction, RuleStep } from './types.ts'
import { isChanged, useDraft, useUnsaved } from './unsaved.ts'

const MOST = 10

function StepPart({ step, event, isFirst, isOnly, onChange, onDrop, ...known }: Known & { step: RuleStep; event: string; isFirst: boolean; isOnly: boolean; onChange: (step: RuleStep) => void; onDrop: () => void }) {
  const t = useText()
  const put = (at: number, action?: RuleAction) => onChange({ ...step, actions: step.actions.flatMap((one, index) => (index === at ? (action ? [action] : []) : [one])) })
  const alone = isAlone(step)
  const hasCondition = !alone && (!isOnly || step.scope !== 'issue' || step.query !== '')
  const usesText = step.actions.some((one) => WRITTEN.includes(one.kind))
  return (
    <Section title={t(step.otherwise ? 'prj.rule.otherwise' : 'prj.rule.then')}>
      <Stack gap={3}>
        <Row gap={2}>
          <Select compact label={t('prj.rule.scope')} value={step.scope} options={scopesFor(event).filter((id) => id !== 'once' || !step.otherwise).map((id) => ({ value: id, label: t(`prj.rule.scope.${id}`) }))} onChange={(scope) => onChange(scoped(step, scope))} />
          {hasCondition ? <SearchField label={t('prj.rule.onlyIf')} placeholder={`${t('prj.rule.onlyIf')}: priority = Highest`} value={step.query} onChange={(query) => onChange({ ...step, query })} /> : null}
        </Row>
        {step.actions.map((action, at) => (
          <ActionRow key={at} {...known} alone={alone} action={action} onChange={(next) => put(at, next)} onDrop={step.actions.length > 1 ? () => put(at) : undefined} />
        ))}
        {usesText ? <Text tone="muted" size="small">{t('prj.rule.words', { list: alone ? WORDS_ALONE : WORDS, more: alone ? COMPUTED_ALONE : COMPUTED })}</Text> : null}
        <Row gap={2}>
          <Button variant="text" disabled={step.actions.length >= MOST} onPress={() => onChange({ ...step, actions: [...step.actions, { kind: alone ? 'create' : 'label', argument: '' }] })}>{t('prj.rule.addAction')}</Button>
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

export function RuleEditor({ place, projectKey, start, config, people, servers, others, onSave, onClose: onLeave }: Known & { place: string; projectKey: string; start: Draft; others: ProjectView[]; onSave: (rule: Draft) => Promise<boolean>; onClose: () => void }) {
  const t = useText()
  const { draft, set, forget } = useDraft(place, start)
  const [busy, setBusy] = useState(false)
  useUnsaved('editor', isChanged(draft, start))
  const onClose = () => {
    forget()
    onLeave()
  }
  const put = (at: number, next?: RuleStep) => {
    const steps = draft.steps.flatMap((one, index) => (index === at ? (next ? [next] : []) : [one]))
    set({ steps: steps.map((one, index) => (index === 0 ? { ...one, otherwise: false } : one)) })
  }
  const last = draft.steps.at(-1)
  const add = (kind: string) => set({ steps: forEvent([...draft.steps, made([{ kind: 'label', argument: '' }], { otherwise: kind === 'otherwise' })], draft.event) })
  const reachable = [...others.map(({ id, name, key }) => ({ value: String(id), label: `${name} (${key})` })), ...start.projects.filter((id) => others.every((one) => one.id !== id)).map((id) => ({ value: String(id), label: t('prj.rule.hiddenProject') }))]
  const submit = async () => {
    setBusy(true)
    if (await onSave(draft)) onClose()
    else setBusy(false)
  }
  const zoneHint = <Text tone="muted" size="small">{t('prj.rule.zoneHint', { zone: draft.zone })}</Text>
  return (
    <Form label={t(draft.id === undefined ? 'prj.rule.new' : 'prj.rule.change')} onSubmit={() => void submit()}>
      <Stack gap={4}>
        <TextField label={t('prj.rule.name')} required autoFocus maxLength={100} value={draft.name} onChange={(name) => set({ name })} />
        <Select label={t('prj.rule.event')} value={draft.event} options={EVENTS.map((id) => ({ value: id, label: t(`prj.rule.${id}`) }))} onChange={(event) => set({ event, also: [], toStatusId: null, field: null, days: [], steps: forEvent(draft.steps, event) })} />
        {TOGETHER.includes(draft.event) ? (
          <MultiSelectField label={t('prj.rule.also')} options={TOGETHER.filter((id) => id !== draft.event).map((id) => ({ value: id, label: t(`prj.rule.${id}`) }))} values={draft.also} onChange={(also) => set({ also })} />
        ) : null}
        <Row gap={2} wrap>
          {hears(draft, 'moved') ? (
            <Select label={t('prj.rule.status')} value={String(draft.toStatusId ?? '')} options={[{ value: '', label: t('prj.rule.anyStatus') }, ...config.statuses.map((status) => ({ value: String(status.id), label: status.name }))]} onChange={(status) => set({ toStatusId: status === '' ? null : Number(status) })} />
          ) : null}
          {hears(draft, 'edited') ? (
            <Select label={t('prj.rule.field')} value={draft.field ?? ''} options={[{ value: '', label: t('prj.rule.anyField') }, ...FIELDS.map((id) => ({ value: id, label: t(`prj.activity.field.${id}`) }))]} onChange={(field) => set({ field: field === '' ? null : field })} />
          ) : null}
        </Row>
        {draft.event === 'daily' ? (
          <Stack gap={2}>
            <OnDays days={draft.days} onChange={(days) => set({ days })} />
            <Select label={t('prj.rule.hour', { zone: draft.zone })} value={String(draft.hour)} options={HOURS} onChange={(hour) => set({ hour: Number(hour), zone: EMPTY.zone })} />
            {zoneHint}
          </Stack>
        ) : null}
        {draft.event === 'called' ? <Text tone="muted" size="small">{t('prj.rule.calledHint')}</Text> : null}
        {draft.event === 'manual' ? <Text tone="muted" size="small">{t('prj.rule.manualHint')}</Text> : null}
        <TextField label={t('prj.rule.onlyIf')} placeholder="type = Bug AND assignee is empty" hint={t('prj.rule.onlyIfHint')} maxLength={1000} value={draft.query} onChange={(query) => set({ query })} />
        <RuleFits projectKey={projectKey} query={draft.query} />
        {reachable.length === 0 ? null : (
          <MultiSelectField label={t('prj.rule.projects')} options={reachable} values={draft.projects.map(String)} onChange={(ids) => set({ projects: ids.map(Number) })} />
        )}
        {draft.projects.length === 0 ? null : <Text tone="muted" size="small">{t('prj.rule.projectsHint')}</Text>}
        {draft.steps.map((step, at) => <StepPart key={at} step={step} event={draft.event} isFirst={at === 0} isOnly={draft.steps.length === 1} config={config} people={people} servers={servers} onChange={(next) => put(at, next)} onDrop={() => put(at)} />)}
        {draft.event !== 'daily' && countsDays(draft) ? zoneHint : null}
        <Row gap={2} wrap>
          {['otherwise', 'then'].map((id) => <Button key={id} variant="outlined" disabled={draft.steps.length >= MOST || (id === 'otherwise' && last !== undefined && isAlone(last))} onPress={() => add(id)}>{t(`prj.rule.add.${id}`)}</Button>)}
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
